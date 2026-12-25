use std::fmt;
use std::process::Command;
use std::time::Duration;

use anyhow::Result;
use jiff::Timestamp;
use serde::{Deserialize, Serialize};

const TEXT_LIMIT: usize = 300;
const SEPARATOR: char = '\u{1f}';

/// Live streams can claim to be absurdly long.
const LONGEST_SONG: Duration = Duration::from_secs(24 * 60 * 60);
const SEEK_THRESHOLD: Duration = Duration::from_secs(1);

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Music {
    title: String,
    artist: Option<String>,
    /// When the song would have started had it played without a pause or seek.
    started_at: Option<Timestamp>,
    length_seconds: Option<u64>,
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
            started_at: None,
            length_seconds: None,
        })
    }

    /// Takes microseconds, as players report them. Players that don't know their position report zero.
    fn with_progress(self, position: &str, length: &str, now: Timestamp) -> Self {
        let parse = |text: &str| text.parse().ok().map(Duration::from_micros);
        let position = parse(position).filter(|position| !position.is_zero());
        let length = parse(length).filter(|length| length.as_secs() > 0 && *length <= LONGEST_SONG);

        Self {
            started_at: position.and_then(|position| now.checked_sub(position).ok()),
            length_seconds: length.map(|length| length.as_secs()),
            ..self
        }
    }

    /// Keeps the start sent earlier unless the song was sought, because each reading differs by some milliseconds.
    pub fn steady(&mut self, earlier: &Self) {
        let is_same_song = self.title == earlier.title && self.artist == earlier.artist;

        if let (true, Some(start), Some(earlier_start)) = (is_same_song, self.started_at, earlier.started_at)
            && start.duration_since(earlier_start).unsigned_abs() < SEEK_THRESHOLD
        {
            self.started_at = earlier.started_at;
        }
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
    let format = [
        "{{status}}",
        "{{title}}",
        "{{artist}}",
        "{{position}}",
        "{{mpris:length}}",
    ]
    .join(&SEPARATOR.to_string());
    let output = Command::new("playerctl")
        .args(["--all-players", "metadata", "--format", &format])
        .output()
        .ok()?;

    playing(&String::from_utf8_lossy(&output.stdout), Timestamp::now())
}

/// How long the keyboard and mouse have been untouched, or zero when that is unknown.
#[cfg(target_os = "linux")]
pub fn idle_time() -> Duration {
    ask_gnome(
        "org.gnome.Mutter.IdleMonitor",
        "/org/gnome/Mutter/IdleMonitor/Core",
        "org.gnome.Mutter.IdleMonitor",
        "GetIdletime",
        &(),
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
    let (id, name, since): (String, String, i64) = ask_extension("GetFocusedApp", &())?;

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

/// Hands the extension what to show in the top bar, as JSON.
#[cfg(target_os = "linux")]
pub fn show_panel(panel: &str) -> Result<()> {
    ask_extension("ShowPanel", &(panel,))
}

#[cfg(not(target_os = "linux"))]
pub fn show_panel(_: &str) -> Result<()> {
    Ok(())
}

#[cfg(target_os = "linux")]
fn ask_extension<T>(method: &str, arguments: &(impl Serialize + zbus::zvariant::DynamicType)) -> Result<T>
where
    T: serde::de::DeserializeOwned + zbus::zvariant::Type,
{
    ask_gnome(
        "org.gnome.Shell",
        "/org/gnome/Shell/Extensions/Kairos",
        "org.gnome.Shell.Extensions.Kairos",
        method,
        arguments,
    )
}

#[cfg(target_os = "linux")]
fn ask_gnome<T>(
    destination: &str,
    path: &str,
    interface: &str,
    method: &str,
    arguments: &(impl Serialize + zbus::zvariant::DynamicType),
) -> Result<T>
where
    T: serde::de::DeserializeOwned + zbus::zvariant::Type,
{
    zbus::block_on(async {
        let reply = zbus::Connection::session()
            .await?
            .call_method(Some(destination), path, Some(interface), method, arguments)
            .await?;

        Ok(reply.body().deserialize()?)
    })
}

fn playing(players: &str, now: Timestamp) -> Option<Music> {
    players.lines().find_map(|player| {
        let mut fields = player.split(SEPARATOR);

        if fields.next()? != "Playing" {
            return None;
        }

        let music = Music::new(fields.next()?, fields.next()?)?;

        Some(music.with_progress(fields.next()?, fields.next()?, now))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_playing_player_counts_as_music() {
        let paused = "Paused\u{1f}Old song\u{1f}Someone\u{1f}5000000\u{1f}\n";
        let players = format!("{paused}Playing\u{1f}Resonance\u{1f}HOME\u{1f}0\u{1f}\n");

        assert_eq!(playing(&players, now()), Music::new("Resonance", "HOME"));
        assert_eq!(playing(paused, now()), None);
        assert_eq!(playing("", now()), None);
    }

    #[test]
    fn a_missing_artist_is_left_out() {
        let music = playing("Playing\u{1f}Resonance\u{1f}\u{1f}0\u{1f}\n", now()).unwrap();

        assert_eq!(music.artist, None);
    }

    fn now() -> Timestamp {
        "2026-12-23T10:00:00Z".parse().unwrap()
    }

    fn song(position: &str, length: &str) -> Music {
        Music::new("Resonance", "HOME")
            .unwrap()
            .with_progress(position, length, now())
    }

    #[test]
    fn the_start_is_worked_out_from_the_position() {
        let music = song("30000000", "168021000");

        assert_eq!(music.started_at, Some("2026-12-23T09:59:30Z".parse().unwrap()));
        assert_eq!(music.length_seconds, Some(168));
    }

    #[test]
    fn unknown_positions_and_lengths_are_left_out() {
        assert_eq!(song("0", "168021000").started_at, None);

        for length in ["", "0", "-1", "9223372036854775807"] {
            assert_eq!(song("30000000", length).length_seconds, None);
        }
    }

    #[test]
    fn the_start_only_moves_after_a_seek_or_a_new_song() {
        let earlier = song("30000000", "");

        let mut jittered = song("30080000", "");
        jittered.steady(&earlier);
        assert_eq!(jittered, earlier);

        let mut sought = song("60000000", "");
        sought.steady(&earlier);
        assert_eq!(sought, song("60000000", ""));

        let mut other = Music {
            title: "Odyssey".into(),
            ..song("30080000", "")
        };
        other.steady(&earlier);
        assert_ne!(other.started_at, earlier.started_at);
    }
}
