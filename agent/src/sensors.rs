use std::fmt;
use std::process::Command;
use std::time::Duration;

use anyhow::Result;
use jiff::Timestamp;
use serde::{Deserialize, Serialize};

const TEXT_LIMIT: usize = 300;
const SEPARATOR: char = '\u{1f}';

#[derive(Debug, PartialEq, Serialize)]
pub struct Music {
    title: String,
    artist: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct FocusedApp {
    pub id: String,
    pub name: String,
    pub since: Timestamp,
}

impl Music {
    pub fn new(title: &str, artist: &str) -> Option<Self> {
        let clean =
            |text: &str| Some(text.trim().chars().take(TEXT_LIMIT).collect::<String>()).filter(|text| !text.is_empty());

        Some(Self {
            title: clean(title)?,
            artist: clean(artist),
        })
    }
}

impl fmt::Display for Music {
    fn fmt(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        write!(formatter, "{}", self.title)?;

        match &self.artist {
            Some(artist) => write!(formatter, " - {artist}"),
            None => Ok(()),
        }
    }
}

pub fn music() -> Option<Music> {
    let format = ["{{status}}", "{{title}}", "{{artist}}"].join(&SEPARATOR.to_string());
    let output = Command::new("playerctl")
        .args(["--all-players", "metadata", "--format", &format])
        .output()
        .ok()?;

    playing(&String::from_utf8_lossy(&output.stdout))
}

/// How long the keyboard and mouse have been untouched, or zero when that is unknown.
#[cfg(target_os = "linux")]
pub fn idle_time() -> Duration {
    ask_gnome(
        "org.gnome.Mutter.IdleMonitor",
        "/org/gnome/Mutter/IdleMonitor/Core",
        "org.gnome.Mutter.IdleMonitor",
        "GetIdletime",
    )
    .map(Duration::from_millis)
    .unwrap_or_default()
}

#[cfg(not(target_os = "linux"))]
pub fn idle_time() -> Duration {
    Duration::ZERO
}

/// The app in front, `None` when there is none, or an error when the GNOME extension is not active.
#[cfg(target_os = "linux")]
pub fn focused_app() -> Result<Option<FocusedApp>> {
    let (id, name, since): (String, String, i64) = ask_gnome(
        "org.gnome.Shell",
        "/org/gnome/Shell/Extensions/Kairos",
        "org.gnome.Shell.Extensions.Kairos",
        "GetFocusedApp",
    )?;

    if id.is_empty() {
        return Ok(None);
    }

    Ok(Some(FocusedApp {
        id,
        name,
        since: Timestamp::from_second(since)?,
    }))
}

#[cfg(not(target_os = "linux"))]
pub fn focused_app() -> Result<Option<FocusedApp>> {
    Ok(None)
}

#[cfg(target_os = "linux")]
fn ask_gnome<T>(destination: &str, path: &str, interface: &str, method: &str) -> Result<T>
where
    T: serde::de::DeserializeOwned + zbus::zvariant::Type,
{
    zbus::block_on(async {
        let reply = zbus::Connection::session()
            .await?
            .call_method(Some(destination), path, Some(interface), method, &())
            .await?;

        Ok(reply.body().deserialize()?)
    })
}

fn playing(players: &str) -> Option<Music> {
    players.lines().find_map(|player| {
        let mut fields = player.split(SEPARATOR);

        if fields.next()? != "Playing" {
            return None;
        }

        Music::new(fields.next()?, fields.next()?)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_playing_player_counts_as_music() {
        let players = "Paused\u{1f}Old song\u{1f}Someone\nPlaying\u{1f}Resonance\u{1f}HOME\n";

        assert_eq!(playing(players), Music::new("Resonance", "HOME"));
        assert_eq!(playing("Paused\u{1f}Old song\u{1f}Someone\n"), None);
        assert_eq!(playing(""), None);
    }

    #[test]
    fn a_missing_artist_is_left_out() {
        assert_eq!(playing("Playing\u{1f}Resonance\u{1f}\n").unwrap().artist, None);
    }
}
