use std::collections::HashSet;
use std::sync::{Mutex, PoisonError};

use laravel::head::{Head, Icon, Media, OgImage, OgType, TwitterCard};
use laravel::prelude::*;
use laravel::storage;
use laravel::storage::NotFound;
use laravel::task;
use laravel::time::civil::Date;
use laravel::time::tz::TimeZone;
use laravel::time::{Dates, Timestamp, ToSpan};
use serde::{Deserialize, Serialize};
use tokio::sync::watch;

const EXPIRES_AFTER_SECONDS: i64 = 90;
const MAX_STREAMS: usize = 200;
const PROFILE_FILE: &str = "profile.json";

pub const DESCRIPTION: &str = "Lagi ngapain sekarang? · What am I up to right now?";
/// The page's light and dark backgrounds, from `resources/css/app.css`.
pub const BACKGROUND: &str = "#fafafa";
const DARK_BACKGROUND: &str = "#111111";

/// The latest report, kept in memory only so no history is ever stored. Only the profile is saved to disk.
pub struct CurrentPresence {
    latest: Mutex<Option<Report>>,
    profile: Mutex<Profile>,
    changes: watch::Sender<()>,
    seats: watch::Sender<Seats>,
}

/// Someone following the page live, who frees their seat when dropped.
pub struct Viewer {
    changes: watch::Receiver<()>,
    seat_changes: watch::Receiver<Seats>,
    seats: watch::Sender<Seats>,
    tab: Option<u32>,
}

/// One seat for each open stream, holding the random number its tab made up.
#[derive(Default)]
struct Seats(Vec<Option<u32>>);

impl Seats {
    /// Counts a tab once, because its old stream can outlive a refresh. Streams without a number count separately.
    fn viewers(&self) -> usize {
        let tabs: HashSet<_> = self.0.iter().flatten().collect();

        tabs.len() + self.0.iter().filter(|tab| tab.is_none()).count()
    }
}

impl Viewer {
    /// Waits for the next report, or ten seconds so an expired one is noticed too.
    ///
    /// Someone joining or leaving only counts while viewers are shared, or the timing would give them away.
    pub async fn next_change(&mut self, shares_viewers: bool) {
        let change = async {
            tokio::select! {
                _ = self.changes.changed() => {}
                _ = self.seat_changes.changed(), if shares_viewers => {}
            }
        };

        let _ = task::timeout(10.seconds(), change).await;
    }
}

impl Drop for Viewer {
    fn drop(&mut self) {
        self.seats.send_if_modified(|seats| {
            let before = seats.viewers();
            if let Some(seat) = seats.0.iter().position(|tab| *tab == self.tab) {
                seats.0.swap_remove(seat);
            }
            seats.viewers() != before
        });
    }
}

pub(crate) struct Report {
    presence: Presence,
    received_at: Timestamp,
}

impl CurrentPresence {
    /// Starts offline, with the profile saved before the server last stopped.
    pub async fn restore() -> Self {
        let profile = match storage::json(PROFILE_FILE).await {
            Ok(profile) => profile,
            Err(error) => {
                if !error.is::<NotFound>() {
                    laravel::report(error);
                }
                Profile::default()
            }
        };

        Self {
            latest: Mutex::default(),
            profile: Mutex::new(profile),
            changes: watch::Sender::new(()),
            seats: watch::Sender::default(),
        }
    }

    pub async fn update(&self, mut presence: Presence) -> laravel::Result<()> {
        if let Some(profile) = presence.profile.take() {
            self.remember(profile).await?;
        }

        *self.latest.lock().unwrap_or_else(PoisonError::into_inner) = Some(Report::new(presence));
        self.changes.send_replace(());

        Ok(())
    }

    async fn remember(&self, profile: Profile) -> laravel::Result<()> {
        if self.profile() == profile {
            return Ok(());
        }

        storage::put(PROFILE_FILE, serde_json::to_vec(&profile)?).await?;
        *self.profile.lock().unwrap_or_else(PoisonError::into_inner) = profile;

        Ok(())
    }

    pub fn profile(&self) -> Profile {
        self.profile.lock().unwrap_or_else(PoisonError::into_inner).clone()
    }

    /// Returns `None` while every seat is taken.
    pub fn join(&self, tab: Option<u32>) -> Option<Viewer> {
        let mut is_seated = false;
        self.seats.send_if_modified(|seats| {
            if seats.0.len() == MAX_STREAMS {
                return false;
            }

            let before = seats.viewers();
            seats.0.push(tab);
            is_seated = true;
            seats.viewers() != before
        });

        is_seated.then(|| Viewer {
            changes: self.changes.subscribe(),
            seat_changes: self.seats.subscribe(),
            seats: self.seats.clone(),
            tab,
        })
    }

    /// How many people follow the page live, counting every tab.
    pub fn viewers(&self) -> usize {
        self.seats.borrow().viewers()
    }

    /// What the mascot dresses up for today, unless the owner turned that off.
    pub fn season(&self) -> Option<Season> {
        if self.profile().hats == Some(false) {
            return None;
        }

        // The server runs on the owner's computer, so this is the owner's date...
        Season::on(laravel::now().with_time_zone(TimeZone::system()).date())
    }

    /// The number of viewers, or `None` unless the owner shares it.
    pub fn public_viewers(&self) -> Option<usize> {
        self.get().shows_viewers?.then(|| self.viewers())
    }

    pub fn get(&self) -> Presence {
        let mut latest = self.latest.lock().unwrap_or_else(PoisonError::into_inner);

        latest.take_if(|report| report.is_over());

        let presence = latest.as_ref().map_or_else(Presence::offline, Report::presence);

        Presence {
            profile: Some(self.profile()),
            ..presence
        }
    }
}

impl Report {
    pub(crate) fn new(presence: Presence) -> Self {
        Self {
            presence: presence.with_assistants(),
            received_at: laravel::now().timestamp(),
        }
    }

    pub(crate) fn presence(&self) -> Presence {
        self.presence.clone()
    }

    /// Whether its sender went offline or was not heard from for too long.
    pub(crate) fn is_over(&self) -> bool {
        self.has_expired() || matches!(self.presence.state, State::Offline)
    }

    fn has_expired(&self) -> bool {
        self.received_at.plus(EXPIRES_AFTER_SECONDS.seconds()).is_past()
    }
}

#[laravel::input]
#[validate(anyone)]
#[derive(Clone, Serialize)]
pub struct Presence {
    /// Left out of an update to keep the current one. The page always receives it.
    pub profile: Option<Profile>,
    pub state: State,
    /// Only sent when the owner switched it on. A day has 25 hours when the clock goes back.
    #[validate(max_value(1500))]
    pub online_minutes_today: Option<u32>,
    #[validate(max_length(140))]
    pub note: Option<String>,
    pub coding: Option<Coding>,
    #[serde(default)]
    pub assistants: Vec<Assistant>,
    /// The first session, for older agents and pages still open during an update.
    pub claude: Option<Assistant>,
    /// Only sent when the owner switched it on.
    pub limits: Option<Limits>,
    pub codex_limits: Option<Limits>,
    /// Only sent when the owner switched it on.
    pub tokens_today: Option<Tokens>,
    pub music: Option<Music>,
    pub app: Option<ActiveApp>,
    /// Lets the page show how many people are watching. Never public itself.
    #[serde(skip_serializing)]
    pub shows_viewers: Option<bool>,
}

#[laravel::input]
#[derive(Clone, PartialEq, Serialize)]
pub struct Profile {
    #[validate(required, max_length(30))]
    pub name: String,
    pub mascot: Mascot,
    /// `false` when the mascot must not dress up for the season.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hats: Option<bool>,
}

impl Default for Profile {
    fn default() -> Self {
        Self {
            name: "kairos".into(),
            mascot: Mascot::Cat,
            hats: None,
        }
    }
}

/// What chat apps show for a shared link. They cache it, so it never includes the current activity.
impl From<&Profile> for Head {
    fn from(profile: &Profile) -> Self {
        // Behind a tunnel requests arrive over plain HTTP, so links come from the configured address...
        let address = laravel::config().app.url.trim_end_matches('/').to_owned();

        Head::new()
            .exact_title(&profile.name)
            .description(DESCRIPTION)
            .canonical_url(format!("{address}/"))
            .og_type(OgType::Website)
            .og_site_name("Kairos")
            .og_image(OgImage::new(format!("{address}{}", profile.mascot.preview_image())).size(1200, 630))
            .twitter_card(TwitterCard::SummaryLargeImage)
            .manifest("/site.webmanifest")
            .apple_touch_icon(Icon::new(profile.mascot.icon(192)).sizes("192x192"))
            .theme_color(BACKGROUND)
            .theme_color_for(Media::Dark, DARK_BACKGROUND)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "lowercase")]
pub enum Mascot {
    Cat,
    Fox,
    Duck,
    Owl,
    Chicken,
    Cow,
    Goat,
    Deer,
    Monkey,
    Capybara,
}

impl Mascot {
    /// Drawn by `scripts/mascot-images.mjs`.
    pub fn preview_image(self) -> String {
        format!("/previews/{}.png", self.id())
    }

    /// The square icon for home screens, in 192 or 512 pixels. Also drawn by `scripts/mascot-images.mjs`.
    pub fn icon(self, size: u32) -> String {
        format!("/icons/{}-{size}.png", self.id())
    }

    /// The name used in reports and files.
    pub fn id(self) -> String {
        format!("{self:?}").to_lowercase()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "lowercase")]
pub enum Season {
    Christmas,
    NewYear,
}

impl Season {
    pub fn id(self) -> &'static str {
        match self {
            Self::Christmas => "christmas",
            Self::NewYear => "newyear",
        }
    }

    pub fn on(date: Date) -> Option<Self> {
        match (date.month(), date.day()) {
            (12, 20..=26) => Some(Self::Christmas),
            (12, 31) | (1, 1..=2) => Some(Self::NewYear),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, Enum)]
#[serde(rename_all = "lowercase")]
pub enum State {
    Online,
    Away,
    Offline,
}

/// `project` is `None` when it is unknown or, with `is_private`, not on the owner's allow list.
#[laravel::input]
#[derive(Clone, Serialize)]
pub struct Coding {
    #[validate(max_length(100))]
    pub project: Option<String>,
    pub is_private: bool,
    #[validate(max_length(100))]
    pub editor: Option<String>,
    #[validate(max_length(50))]
    pub language: Option<String>,
    pub since: Timestamp,
}

/// `project` is `None` when the project is not on the owner's allow list.
#[laravel::input]
#[derive(Clone, Serialize)]
pub struct Assistant {
    #[serde(default)]
    pub tool: Tool,
    pub activity: Activity,
    #[validate(max_length(100))]
    pub project: Option<String>,
    pub since: Timestamp,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, Enum)]
#[serde(rename_all = "lowercase")]
pub enum Activity {
    Working,
    Permission,
    Waiting,
    Idle,
}

#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, Enum)]
#[serde(rename_all = "lowercase")]
pub enum Tool {
    #[default]
    Claude,
    Codex,
}

impl Tool {
    pub fn name(self) -> &'static str {
        match self {
            Self::Claude => "Claude",
            Self::Codex => "Codex",
        }
    }
}

/// Tokens Claude used today. `processed` counts everything read and written.
#[laravel::input]
#[derive(Clone, Serialize)]
pub struct Tokens {
    pub written: u64,
    pub processed: u64,
}

/// Usage for one AI subscription.
#[laravel::input]
#[derive(Clone, Serialize)]
pub struct Limits {
    pub five_hour: Option<LimitWindow>,
    pub seven_day: Option<LimitWindow>,
    /// How many points the 5-hour window rose since the last prompt.
    #[validate(max_value(100))]
    pub gained_since_prompt: Option<u8>,
}

#[laravel::input]
#[derive(Clone, Serialize)]
pub struct LimitWindow {
    #[validate(max_value(100))]
    pub used_percentage: u8,
    pub resets_at: Timestamp,
}

#[laravel::input]
#[derive(Clone, Serialize)]
pub struct Music {
    #[validate(required, max_length(300))]
    pub title: String,
    #[validate(max_length(300))]
    pub artist: Option<String>,
    /// When the song would have started had it played without a pause or seek.
    pub started_at: Option<Timestamp>,
    /// `None` when it is unknown or endless, like a live stream.
    pub length_seconds: Option<u32>,
}

#[laravel::input]
#[derive(Clone, Serialize)]
pub struct ActiveApp {
    #[validate(required, max_length(100))]
    pub name: String,
    pub since: Timestamp,
}

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Scenario {
    Online,
    Coding,
    Claude,
    Codex,
    Assistants,
    Private,
    Music,
    Away,
    Offline,
}

impl Presence {
    pub fn offline() -> Self {
        Self::quiet(State::Offline)
    }

    /// Only what members of a room may see of each other. The agent leaves out project names unless its owner shares them.
    pub fn for_room(self) -> Self {
        Self {
            online_minutes_today: None,
            limits: None,
            codex_limits: None,
            tokens_today: None,
            shows_viewers: None,
            ..self
        }
    }

    pub fn sample(scenario: Scenario, mascot: Mascot) -> Self {
        let presence = match scenario {
            Scenario::Online => Self {
                note: Some("lagi ngopi".into()),
                app: Some(app("Files", 3)),
                ..Self::quiet(State::Online)
            },
            Scenario::Coding => Self {
                coding: Some(Coding {
                    editor: Some("VS Code".into()),
                    language: Some("typescriptreact".into()),
                    ..coding(Some("kairos"), 80)
                }),
                music: Some(music()),
                app: Some(app("VS Code", 12)),
                ..Self::quiet(State::Online)
            },
            Scenario::Claude => Self {
                coding: Some(coding(Some("kairos"), 80)),
                claude: Some(claude(Activity::Working, Some("kairos"), 4)),
                limits: Some(limits()),
                tokens_today: Some(Tokens {
                    written: 342_437,
                    processed: 37_358_223,
                }),
                online_minutes_today: Some(320),
                music: Some(music()),
                app: Some(app("Terminal", 26)),
                ..Self::quiet(State::Online)
            },
            Scenario::Codex => Self {
                coding: Some(coding(Some("kairos"), 25)),
                claude: Some(Assistant {
                    tool: Tool::Codex,
                    ..claude(Activity::Working, Some("kairos"), 6)
                }),
                ..Self::quiet(State::Online)
            },
            Scenario::Assistants => Self {
                limits: Some(limits()),
                codex_limits: Some(Limits {
                    five_hour: Some(LimitWindow {
                        used_percentage: 92,
                        resets_at: minutes_ago(-87),
                    }),
                    seven_day: Some(LimitWindow {
                        used_percentage: 76,
                        resets_at: minutes_ago(-8100),
                    }),
                    gained_since_prompt: None,
                }),
                coding: Some(coding(Some("kairos"), 25)),
                assistants: vec![
                    claude(Activity::Working, Some("kairos"), 4),
                    Assistant {
                        tool: Tool::Codex,
                        ..claude(Activity::Permission, Some("docs"), 6)
                    },
                    claude(Activity::Idle, None, 2),
                ],
                ..Self::quiet(State::Online)
            },
            Scenario::Private => Self {
                coding: Some(coding(None, 45)),
                claude: Some(claude(Activity::Permission, None, 2)),
                ..Self::quiet(State::Online)
            },
            Scenario::Music => Self {
                music: Some(Music {
                    title: "lofi hip hop radio 📚 beats to relax/study to, all night long without a single break"
                        .into(),
                    artist: Some("Lofi Girl".into()),
                    started_at: Some(minutes_ago(72)),
                    length_seconds: None,
                }),
                app: Some(app("Chrome", 38)),
                ..Self::quiet(State::Online)
            },
            Scenario::Away => Self {
                claude: Some(claude(Activity::Working, Some("kairos"), 17)),
                ..Self::quiet(State::Away)
            },
            Scenario::Offline => Self::offline(),
        };

        Self {
            profile: Some(Profile {
                name: "lyraeth".into(),
                mascot,
                hats: None,
            }),
            ..presence.with_assistants()
        }
    }

    fn with_assistants(mut self) -> Self {
        if self.assistants.is_empty() {
            self.assistants.extend(self.claude.clone());
        } else {
            self.claude = self.assistants.first().cloned();
        }
        self
    }

    fn quiet(state: State) -> Self {
        Self {
            profile: None,
            state,
            online_minutes_today: None,
            note: None,
            coding: None,
            assistants: Vec::new(),
            claude: None,
            limits: None,
            codex_limits: None,
            tokens_today: None,
            music: None,
            app: None,
            shows_viewers: None,
        }
    }
}

fn coding(project: Option<&str>, minutes: i64) -> Coding {
    Coding {
        project: project.map(Into::into),
        is_private: project.is_none(),
        editor: None,
        language: None,
        since: minutes_ago(minutes),
    }
}

fn claude(activity: Activity, project: Option<&str>, minutes: i64) -> Assistant {
    Assistant {
        tool: Tool::Claude,
        activity,
        project: project.map(Into::into),
        since: minutes_ago(minutes),
    }
}

fn limits() -> Limits {
    Limits {
        five_hour: Some(LimitWindow {
            used_percentage: 23,
            resets_at: minutes_ago(-130),
        }),
        seven_day: Some(LimitWindow {
            used_percentage: 64,
            resets_at: minutes_ago(-4500),
        }),
        gained_since_prompt: Some(3),
    }
}

fn music() -> Music {
    Music {
        title: "Resonance".into(),
        artist: Some("HOME".into()),
        started_at: Some(minutes_ago(1)),
        length_seconds: Some(212),
    }
}

fn app(name: &str, minutes: i64) -> ActiveApp {
    ActiveApp {
        name: name.into(),
        since: minutes_ago(minutes),
    }
}

fn minutes_ago(minutes: i64) -> Timestamp {
    laravel::now().minus(minutes.minutes()).timestamp()
}
