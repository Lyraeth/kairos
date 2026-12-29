use std::time::{Duration, SystemTime};

use anyhow::{Context, Result};
use jiff::Timestamp;
use serde::Serialize;

use crate::codex_limits;
use crate::config::Config;
use crate::control::Control;
use crate::editor::{self, EditorContext, EditorUse};
use crate::language::tr;
use crate::limits::{self, Limits};
use crate::profile::Profile;
use crate::sensors::{self, Music};
use crate::sessions::{self, Activity, Session, Tool};
use crate::today::OnlineToday;
use crate::tokens::{self, Tokens};

const SEND_TIMEOUT: Duration = Duration::from_secs(5);
const LANGUAGE_LIMIT: usize = 50;

/// Everything that leaves this computer.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Report {
    profile: Option<Profile>,
    state: State,
    online_minutes_today: Option<u64>,
    note: Option<String>,
    coding: Option<Coding>,
    assistants: Vec<Assistant>,
    /// Older servers only understand the first session.
    claude: Option<Assistant>,
    limits: Option<Limits>,
    codex_limits: Option<Limits>,
    tokens_today: Option<Tokens>,
    music: Option<Music>,
    app: Option<ActiveApp>,
    /// Tells the server whether the page may show how many people are watching.
    shows_viewers: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
struct ActiveApp {
    name: String,
    since: Timestamp,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
struct Coding {
    project: Option<String>,
    is_private: bool,
    editor: Option<String>,
    language: Option<String>,
    since: Timestamp,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
struct Assistant {
    tool: Tool,
    activity: Activity,
    project: Option<String>,
    since: Timestamp,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
enum State {
    Online,
    Away,
    Offline,
}

impl State {
    fn from_activity(is_idle: bool, music: bool) -> Self {
        if is_idle && !music { Self::Away } else { Self::Online }
    }
}

impl Report {
    pub fn offline() -> Self {
        Self {
            profile: None,
            state: State::Offline,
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
            shows_viewers: false,
        }
    }

    /// What members of a room may see, which is less than the owner's own page can show.
    pub fn for_rooms(&self, names_projects: bool) -> Self {
        let mut shared = Self {
            online_minutes_today: None,
            limits: None,
            codex_limits: None,
            tokens_today: None,
            shows_viewers: false,
            ..self.clone()
        };
        if names_projects {
            return shared;
        }

        if let Some(coding) = &mut shared.coding {
            coding.is_private |= coding.project.take().is_some();
        }
        for assistant in shared.assistants.iter_mut().chain(&mut shared.claude) {
            assistant.project = None;
        }

        shared
    }

    pub fn collect(control: &Control, config: &Config, codex: &mut codex_limits::Reader) -> Self {
        if control.paused {
            return Self {
                profile: control.profile.clone(),
                ..Self::offline()
            };
        }

        let (music, is_idle) = activity(control, config);
        let mut report = Self::assemble(control, &sessions::active(), music, is_idle);
        if control.shows_limits {
            report.limits = limits::current();
            report.codex_limits = codex.current();
        }
        report.add_today(control, OnlineToday::load());
        report.add_tokens(control, tokens::today());

        if !is_idle {
            report.add_app(control);
        }

        report
    }

    /// Ignores differences from the last report that are only measurement noise.
    pub fn steady(&mut self, earlier: &Self) {
        if let (Some(music), Some(earlier)) = (&mut self.music, &earlier.music) {
            music.steady(earlier);
        }
    }

    fn add_today(&mut self, control: &Control, today: OnlineToday) {
        self.online_minutes_today = control.shows_today.then(|| today.minutes());
    }

    fn add_tokens(&mut self, control: &Control, tokens: Tokens) {
        self.tokens_today = control.shows_tokens.then_some(tokens);
    }

    fn add_app(&mut self, control: &Control) {
        let focused = sensors::focused_app().ok().flatten();
        let app = focused.as_ref().and_then(|focused| control.public_app(focused));
        let is_editor = app.as_ref().is_some_and(|app| app.is_editor);

        self.app = focused.as_ref().zip(app).map(|(focused, app)| ActiveApp {
            name: app.name,
            since: focused.since,
        });

        if let Some(editor) = editor::current(focused.filter(|_| is_editor)) {
            self.add_editor(control, &editor, editor.context());
        }
    }

    fn add_editor(&mut self, control: &Control, editor: &EditorUse, context: Option<EditorContext>) {
        // The editor may have been hidden since it was last in front...
        let Some(app) = control.public_app(&editor.app) else {
            return;
        };
        let context = context.unwrap_or_default();
        let coding = self.coding.get_or_insert(Coding {
            project: None,
            is_private: false,
            editor: None,
            language: None,
            since: editor.since,
        });

        coding.since = coding.since.min(editor.since);
        coding.editor = Some(app.name);
        coding.language = context.language.filter(|language| language.len() <= LANGUAGE_LIMIT);

        if let Some(folder) = context.project {
            coding.project = control.project_name(&folder).map(Into::into);
            coding.is_private = coding.project.is_none();
        }
    }

    /// Sends it to the owner's own page, if they have one.
    pub fn send(&self, config: &Config) -> Result<()> {
        if !config.has_page() {
            return Ok(());
        }

        let client: ureq::Agent = ureq::Agent::config_builder()
            .timeout_global(Some(SEND_TIMEOUT))
            .max_redirects(0)
            .build()
            .into();

        client
            .put(format!("{}/api/presence", config.server.trim_end_matches('/')))
            .header("accept", "application/json")
            .header("authorization", format!("Bearer {}", config.token))
            .send_json(self)
            .with_context(|| tr!("the server did not accept the status", "server tidak menerima status"))?;

        Ok(())
    }

    pub fn describe_state(control: &Control, config: &Config) -> &'static str {
        let (music, is_idle) = activity(control, config);
        match State::from_activity(is_idle, music.is_some()) {
            State::Online => "online",
            State::Away => "AFK",
            State::Offline => "offline",
        }
    }

    #[cfg(target_os = "linux")]
    /// The message and music it shares, for the owner's own panel.
    pub fn highlights(&self) -> Vec<String> {
        let music = self.music.as_ref().map(|music| format!("♪ {music}"));

        self.note.clone().into_iter().chain(music).collect()
    }

    pub fn is_online(&self) -> bool {
        self.state == State::Online
    }

    pub fn is_offline(&self) -> bool {
        self.state == State::Offline
    }

    fn assemble(control: &Control, sessions: &[Session], music: Option<Music>, is_idle: bool) -> Self {
        let assistants: Vec<_> = sessions
            .iter()
            .map(|session| Assistant {
                tool: session.tool,
                activity: session.activity,
                project: control.project_name(&session.project).map(Into::into),
                since: session.since,
            })
            .collect();
        let note = control.note.as_ref().and_then(|note| note.text_at(SystemTime::now()));

        Self {
            profile: control.profile.clone(),
            state: State::from_activity(is_idle, music.is_some()),
            online_minutes_today: None,
            note: note.map(Into::into),
            coding: if is_idle {
                None
            } else {
                Coding::from_sessions(control, sessions)
            },
            claude: assistants.first().cloned().map(|mut first| {
                if first.activity != Activity::Working {
                    first.activity = Activity::Waiting;
                }
                first
            }),
            assistants,
            limits: None,
            codex_limits: None,
            tokens_today: None,
            music,
            app: None,
            shows_viewers: control.shows_viewers,
        }
    }
}

fn activity(control: &Control, config: &Config) -> (Option<Music>, bool) {
    let music = if control.music_hidden { None } else { sensors::music() };
    let is_idle = sensors::idle_time() >= Duration::from_secs(config.away_after_minutes * 60);
    (music, is_idle)
}

impl Coding {
    fn from_sessions(control: &Control, sessions: &[Session]) -> Option<Self> {
        let project = control.project_name(&sessions.first()?.project).map(String::from);

        Some(Self {
            is_private: project.is_none(),
            project,
            editor: None,
            language: None,
            since: sessions.iter().map(|session| session.started_at).min()?,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::control::Note;
    use crate::profile::Mascot;

    #[test]
    fn idle_means_away_unless_music_is_playing() {
        let control = Control::default();

        assert_eq!(Report::assemble(&control, &[], None, true).state, State::Away);
        assert_eq!(Report::assemble(&control, &[], None, false).state, State::Online);
        assert_eq!(
            Report::assemble(&control, &[], Music::new("Resonance", "HOME"), true).state,
            State::Online
        );
    }

    fn session(project: &str) -> Session {
        Session {
            tool: Tool::Codex,
            project: project.into(),
            activity: Activity::Working,
            since: Timestamp::UNIX_EPOCH,
            started_at: Timestamp::UNIX_EPOCH,
            updated_at: Timestamp::UNIX_EPOCH,
        }
    }

    #[test]
    fn an_ai_can_keep_working_while_the_owner_is_away() {
        let report = Report::assemble(&Control::default(), &[session("/work/kairos")], None, true);

        assert_eq!(report.state, State::Away);
        assert_eq!(report.coding, None);
        let assistant = report.claude.unwrap();
        assert_eq!((assistant.tool, assistant.activity), (Tool::Codex, Activity::Working));
    }

    #[test]
    fn every_session_keeps_its_activity_and_only_allowed_project_names() {
        let mut control = Control::default();
        control.allow_project("/work/kairos".into(), None).unwrap();
        let sessions = [
            session("/work/kairos"),
            Session {
                tool: Tool::Claude,
                ..session("/work/client-x")
            },
            Session {
                activity: Activity::Waiting,
                since: Timestamp::UNIX_EPOCH + jiff::SignedDuration::from_mins(3),
                ..session("/work/kairos")
            },
        ];
        let report = Report::assemble(&control, &sessions, None, false);

        assert_eq!(report.assistants.len(), 3);
        assert_eq!(report.claude.as_ref(), report.assistants.first());
        assert_eq!(report.assistants[0].project.as_deref(), Some("kairos"));
        assert_eq!(report.assistants[1].tool, Tool::Claude);
        assert_eq!(report.assistants[1].project, None);
        assert_eq!(report.assistants[2].activity, Activity::Waiting);
        assert_eq!(report.assistants[2].since, sessions[2].since);
        assert!(!serde_json::to_string(&report).unwrap().contains("client-x"));
        assert!(
            !serde_json::to_string(&report.for_rooms(false))
                .unwrap()
                .contains("kairos")
        );
        assert_eq!(report.for_rooms(true).assistants, report.assistants);
    }

    #[test]
    fn older_servers_can_still_read_the_first_session() {
        for activity in [Activity::Permission, Activity::Idle] {
            let session = Session {
                activity,
                ..session("/work/kairos")
            };
            let report = Report::assemble(&Control::default(), &[session], None, false);
            assert_eq!(report.assistants[0].activity, activity);
            assert_eq!(report.claude.unwrap().activity, Activity::Waiting);
        }
    }

    #[test]
    fn folders_outside_the_allow_list_never_leave_the_computer() {
        let report = Report::assemble(&Control::default(), &[session("/work/client-x")], None, false);

        assert!(!serde_json::to_string(&report).unwrap().contains("client-x"));
        assert!(report.coding.is_some());
    }

    #[test]
    fn time_online_stays_private_until_switched_on() {
        let mut control = Control::default();
        let mut report = Report::assemble(&control, &[], None, false);

        report.add_today(&control, OnlineToday::load());
        assert_eq!(report.online_minutes_today, None);

        control.shows_today = true;
        report.add_today(&control, OnlineToday::load());
        assert!(report.online_minutes_today.is_some());
    }

    #[test]
    fn tokens_stay_private_until_switched_on() {
        let tokens = Tokens {
            written: 5,
            processed: 100,
        };
        let mut control = Control::default();
        let mut report = Report::assemble(&control, &[], None, false);

        report.add_tokens(&control, tokens);
        assert_eq!(report.tokens_today, None);

        control.shows_tokens = true;
        report.add_tokens(&control, tokens);
        assert_eq!(report.tokens_today, Some(tokens));
    }

    #[test]
    fn viewers_stay_private_until_switched_on_and_while_paused() {
        let mut control = Control::default();
        assert!(!Report::assemble(&control, &[], None, false).shows_viewers);

        control.shows_viewers = true;
        assert!(Report::assemble(&control, &[], None, false).shows_viewers);
        assert!(!Report::offline().shows_viewers);
    }

    fn editing(folder: &str) -> Report {
        let mut control = Control {
            shows_all_apps: true,
            ..Control::default()
        };
        control.allow_project("/work/kairos".into(), None).unwrap();
        let editor: EditorUse = serde_json::from_value(serde_json::json!({
            "app": { "id": "code.desktop", "name": "VS Code", "since": "1970-01-01T00:00:00Z" },
            "since": "1970-01-01T00:00:00Z",
            "seen_at": "1970-01-01T00:00:00Z",
        }))
        .unwrap();
        let context = serde_json::from_value(serde_json::json!({
            "editor": "vscode", "project": folder, "language": "rust",
        }))
        .unwrap();
        let mut report = Report::assemble(&control, &[], None, false);
        report.add_editor(&control, &editor, Some(context));

        report
    }

    #[test]
    fn an_editor_names_only_allowed_projects() {
        let allowed = editing("/work/kairos").coding.unwrap();
        assert_eq!(allowed.project.as_deref(), Some("kairos"));
        assert_eq!(allowed.language.as_deref(), Some("rust"));

        let private = editing("/work/client-x");
        assert!(!serde_json::to_string(&private).unwrap().contains("client-x"));
        assert!(private.coding.unwrap().is_private);
    }

    #[test]
    fn rooms_get_no_usage_and_name_projects_only_when_switched_on() {
        let mut report = editing("/work/kairos");
        report.claude = Some(Assistant {
            tool: Tool::Claude,
            activity: Activity::Working,
            project: Some("kairos".into()),
            since: Timestamp::UNIX_EPOCH,
        });
        report.online_minutes_today = Some(320);
        report.limits = Some(Limits::default());
        report.codex_limits = Some(Limits::default());
        report.tokens_today = Some(Tokens::default());

        let shared = report.for_rooms(false);

        assert!(!serde_json::to_string(&shared).unwrap().contains("kairos"));
        let coding = shared.coding.unwrap();
        assert!(coding.is_private);
        assert_eq!(coding.editor.as_deref(), Some("VS Code"));
        assert_eq!(shared.online_minutes_today, None);
        assert_eq!(shared.limits, None);
        assert_eq!(shared.codex_limits, None);
        assert_eq!(shared.tokens_today, None);

        let named = report.for_rooms(true);

        let coding = named.coding.unwrap();
        assert_eq!(coding.project.as_deref(), Some("kairos"));
        assert!(!coding.is_private);
        assert_eq!(named.claude.unwrap().project.as_deref(), Some("kairos"));
        assert_eq!(named.online_minutes_today, None);
        assert_eq!(named.limits, None);
        assert_eq!(named.codex_limits, None);
        assert_eq!(named.tokens_today, None);
    }

    #[test]
    fn pausing_shares_only_the_profile() {
        let profile = Profile {
            name: "Budi".into(),
            mascot: Mascot::Fox,
            hats: None,
        };
        let control = Control {
            profile: Some(profile.clone()),
            paused: true,
            note: Some(Note::new("lagi ngopi", None).unwrap()),
            ..Control::default()
        };
        let config = Config {
            server: String::new(),
            token: String::new(),
            away_after_minutes: 5,
        };

        let expected = Report {
            profile: Some(profile),
            ..Report::offline()
        };
        assert_eq!(
            Report::collect(&control, &config, &mut codex_limits::Reader::default()),
            expected
        );
    }
}
