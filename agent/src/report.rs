use std::time::{Duration, SystemTime};

use anyhow::{Context, Result};
use serde::Serialize;

use crate::config::Config;
use crate::control::Control;
use crate::sensors::{self, Music};

const SEND_TIMEOUT: Duration = Duration::from_secs(5);

/// Everything that leaves this computer.
#[derive(Debug, PartialEq, Serialize)]
pub struct Report {
    state: State,
    note: Option<String>,
    music: Option<Music>,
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
            music: None,
        }
    }

    pub fn collect(control: &Control, config: &Config) -> Self {
        if control.paused {
            return Self::offline();
        }

        let music = if control.music_hidden { None } else { sensors::music() };
        let is_idle = sensors::idle_time() >= Duration::from_secs(config.away_after_minutes * 60);

        Self::assemble(control, music, is_idle)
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

    fn assemble(control: &Control, music: Option<Music>, is_idle: bool) -> Self {
        let note = control.note.as_ref().and_then(|note| note.text_at(SystemTime::now()));

        Self {
            state: if is_idle && music.is_none() {
                State::Away
            } else {
                State::Online
            },
            note: note.map(Into::into),
            music,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn idle_means_away_unless_music_is_playing() {
        let control = Control::default();

        assert_eq!(Report::assemble(&control, None, true).state, State::Away);
        assert_eq!(Report::assemble(&control, None, false).state, State::Online);
        assert_eq!(
            Report::assemble(&control, Music::new("Resonance", "HOME"), true).state,
            State::Online
        );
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
