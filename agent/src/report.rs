use std::time::{Duration, SystemTime};

use anyhow::{Context, Result};
use jiff::Timestamp;
use serde::Serialize;

use crate::claude::{self, Activity, Session};
use crate::config::Config;
use crate::control::Control;
use crate::editor;
use crate::sensors::{self, Music};

const SEND_TIMEOUT: Duration = Duration::from_secs(5);

/// Everything that leaves this computer.
#[derive(Debug, PartialEq, Serialize)]
pub struct Report {
    state: State,
    note: Option<String>,
    coding: Option<Coding>,
    claude: Option<Claude>,
    music: Option<Music>,
    app: Option<ActiveApp>,
}

#[derive(Debug, PartialEq, Serialize)]
struct ActiveApp {
    name: String,
    since: Timestamp,
}

#[derive(Debug, PartialEq, Serialize)]
struct Coding {
    project: Option<String>,
    since: Timestamp,
}

#[derive(Debug, PartialEq, Serialize)]
struct Claude {
    activity: Activity,
    project: Option<String>,
    since: Timestamp,
}

#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
enum State {
    Online,
    Away,
    Offline,
}

impl Report {
    pub fn offline() -> Self {
        Self {
            state: State::Offline,
            note: None,
            coding: None,
            claude: None,
            music: None,
            app: None,
        }
    }

    pub fn collect(control: &Control, config: &Config) -> Self {
        if control.paused {
            return Self::offline();
        }

        let music = if control.music_hidden { None } else { sensors::music() };
        let is_idle = sensors::idle_time() >= Duration::from_secs(config.away_after_minutes * 60);

        let mut report = Self::assemble(control, &claude::sessions(), music, is_idle);

        if !is_idle {
            report.add_app(control);
        }

        report
    }

    fn add_app(&mut self, control: &Control) {
        let focused = sensors::focused_app().ok().flatten();
        let allowed = focused.and_then(|focused| Some((control.public_app(&focused)?, focused.since)));
        let is_editor = allowed.as_ref().is_some_and(|(app, _)| app.is_editor);

        self.app = allowed.map(|(app, since)| ActiveApp { name: app.name, since });

        if let Some(editor_since) = editor::active_since(is_editor) {
            let coding = self.coding.get_or_insert(Coding {
                project: None,
                since: editor_since,
            });
            coding.since = coding.since.min(editor_since);
        }
    }

    pub fn send(&self, config: &Config) -> Result<()> {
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
            .context("server tidak menerima status")?;

        Ok(())
    }

    pub fn describe_state(&self) -> &'static str {
        match self.state {
            State::Online => "online",
            State::Away => "away",
            State::Offline => "offline",
        }
    }

    pub fn is_offline(&self) -> bool {
        self.state == State::Offline
    }

    fn assemble(control: &Control, sessions: &[Session], music: Option<Music>, is_idle: bool) -> Self {
        let note = control.note.as_ref().and_then(|note| note.text_at(SystemTime::now()));

        Self {
            state: if is_idle && music.is_none() {
                State::Away
            } else {
                State::Online
            },
            note: note.map(Into::into),
            coding: if is_idle {
                None
            } else {
                Coding::from_sessions(control, sessions)
            },
            claude: sessions.first().map(|session| Claude {
                activity: session.activity,
                project: control.project_name(&session.project).map(Into::into),
                since: session.since,
            }),
            music,
            app: None,
        }
    }
}

impl Coding {
    fn from_sessions(control: &Control, sessions: &[Session]) -> Option<Self> {
        Some(Self {
            project: control.project_name(&sessions.first()?.project).map(Into::into),
            since: sessions.iter().map(|session| session.started_at).min()?,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
            project: project.into(),
            activity: Activity::Working,
            since: Timestamp::UNIX_EPOCH,
            started_at: Timestamp::UNIX_EPOCH,
            updated_at: Timestamp::UNIX_EPOCH,
        }
    }

    #[test]
    fn claude_can_keep_working_while_the_owner_is_away() {
        let report = Report::assemble(&Control::default(), &[session("/work/kairos")], None, true);

        assert_eq!(report.state, State::Away);
        assert_eq!(report.coding, None);
        assert_eq!(report.claude.unwrap().activity, Activity::Working);
    }

    #[test]
    fn folders_outside_the_allow_list_never_leave_the_computer() {
        let report = Report::assemble(&Control::default(), &[session("/work/client-x")], None, false);

        assert!(!serde_json::to_string(&report).unwrap().contains("client-x"));
        assert!(report.coding.is_some());
    }

    #[test]
    fn pausing_shares_nothing() {
        let control = Control {
            paused: true,
            ..Control::default()
        };
        let config = Config {
            server: String::new(),
            token: String::new(),
            away_after_minutes: 5,
        };

        assert_eq!(Report::collect(&control, &config), Report::offline());
    }
}
