use laravel::time::{Dates, Timestamp, ToSpan};
use serde::{Deserialize, Serialize};

#[derive(Serialize)]
pub struct Presence {
    pub state: State,
    pub note: Option<String>,
    pub coding: Option<Coding>,
    pub claude: Option<Claude>,
    pub music: Option<Music>,
    pub app: Option<ActiveApp>,
}

#[derive(Serialize)]
#[serde(rename_all = "lowercase")]
pub enum State {
    Online,
    Away,
    Offline,
}

/// `project` is `None` when the project is not on the owner's allow list.
#[derive(Serialize)]
pub struct Coding {
    pub project: Option<String>,
    pub since: Timestamp,
}

/// `project` is `None` when the project is not on the owner's allow list.
#[derive(Serialize)]
pub struct Claude {
    pub activity: ClaudeActivity,
    pub project: Option<String>,
    pub since: Timestamp,
}

#[derive(Serialize)]
#[serde(rename_all = "lowercase")]
pub enum ClaudeActivity {
    Working,
    Waiting,
}

#[derive(Serialize)]
pub struct Music {
    pub title: String,
    pub artist: String,
}

#[derive(Serialize)]
pub struct ActiveApp {
    pub name: String,
    pub since: Timestamp,
}

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Scenario {
    Online,
    Coding,
    Claude,
    Private,
    Music,
    Away,
    Offline,
}

impl Presence {
    pub fn offline() -> Self {
        Self::quiet(State::Offline)
    }

    pub fn sample(scenario: Scenario) -> Self {
        match scenario {
            Scenario::Online => Self {
                note: Some("lagi ngopi".into()),
                app: Some(app("Files", 3)),
                ..Self::quiet(State::Online)
            },
            Scenario::Coding => Self {
                coding: Some(coding(Some("kairos"), 80)),
                music: Some(music()),
                app: Some(app("VS Code", 12)),
                ..Self::quiet(State::Online)
            },
            Scenario::Claude => Self {
                coding: Some(coding(Some("kairos"), 80)),
                claude: Some(claude(ClaudeActivity::Working, Some("kairos"), 4)),
                music: Some(music()),
                app: Some(app("Terminal", 26)),
                ..Self::quiet(State::Online)
            },
            Scenario::Private => Self {
                coding: Some(coding(None, 45)),
                claude: Some(claude(ClaudeActivity::Waiting, None, 2)),
                ..Self::quiet(State::Online)
            },
            Scenario::Music => Self {
                music: Some(Music {
                    title: "lofi hip hop radio 📚 beats to relax/study to, all night long without a single break"
                        .into(),
                    artist: "Lofi Girl".into(),
                }),
                app: Some(app("Chrome", 38)),
                ..Self::quiet(State::Online)
            },
            Scenario::Away => Self {
                claude: Some(claude(ClaudeActivity::Working, Some("kairos"), 17)),
                ..Self::quiet(State::Away)
            },
            Scenario::Offline => Self::offline(),
        }
    }

    fn quiet(state: State) -> Self {
        Self {
            state,
            note: None,
            coding: None,
            claude: None,
            music: None,
            app: None,
        }
    }
}

fn coding(project: Option<&str>, minutes: i64) -> Coding {
    Coding {
        project: project.map(Into::into),
        since: minutes_ago(minutes),
    }
}

fn claude(activity: ClaudeActivity, project: Option<&str>, minutes: i64) -> Claude {
    Claude {
        activity,
        project: project.map(Into::into),
        since: minutes_ago(minutes),
    }
}

fn music() -> Music {
    Music {
        title: "Resonance".into(),
        artist: "HOME".into(),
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
