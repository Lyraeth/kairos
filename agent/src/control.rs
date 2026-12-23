use std::collections::BTreeMap;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};

use crate::config;

const NOTE_LIMIT: usize = 140;
const PROJECT_LIMIT: usize = 100;

/// What the owner chose to share, changed by the CLI and read by the running agent.
#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Control {
    pub paused: bool,
    pub music_hidden: bool,
    pub note: Option<Note>,
    /// Project folders that may be named publicly, with the name to show.
    pub projects: BTreeMap<PathBuf, String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Note {
    text: String,
    expires_at: Option<SystemTime>,
}

impl Control {
    pub fn load() -> Result<Self> {
        match fs::read(path()?) {
            Ok(contents) => serde_json::from_slice(&contents).context("control.json tidak valid"),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(Self::default()),
            Err(error) => Err(error).context("tidak bisa membaca control.json"),
        }
    }

    pub fn save(&self) -> Result<()> {
        let path = path()?;
        let draft = path.with_extension("tmp");

        config::write_private(&draft, &serde_json::to_vec_pretty(self)?)?;
        fs::rename(draft, path)?;

        Ok(())
    }
}

impl Control {
    pub fn allow_project(&mut self, folder: PathBuf, name: Option<String>) -> Result<()> {
        let name = name
            .or_else(|| Some(folder.file_name()?.to_string_lossy().into_owned()))
            .context("folder ini perlu --name")?;
        let name = name.trim();
        ensure!(!name.is_empty(), "nama project kosong");
        ensure!(
            name.chars().count() <= PROJECT_LIMIT,
            "nama project maksimal {PROJECT_LIMIT} karakter"
        );
        self.projects.insert(folder, name.into());

        Ok(())
    }

    /// The public name for a folder, or `None` when it must stay private.
    pub fn project_name(&self, folder: &Path) -> Option<&str> {
        folder
            .ancestors()
            .find_map(|ancestor| self.projects.get(ancestor))
            .map(String::as_str)
    }
}

impl Note {
    pub fn new(text: &str, lasts: Option<Duration>) -> Result<Self> {
        let text = text.trim();
        ensure!(!text.is_empty(), "pesan status kosong");
        ensure!(
            text.chars().count() <= NOTE_LIMIT,
            "pesan status maksimal {NOTE_LIMIT} karakter"
        );

        Ok(Self {
            text: text.into(),
            expires_at: lasts.map(|lasts| SystemTime::now() + lasts),
        })
    }

    pub fn remaining_at(&self, now: SystemTime) -> Option<Duration> {
        self.expires_at?.duration_since(now).ok()
    }

    pub fn text_at(&self, now: SystemTime) -> Option<&str> {
        let expired = self.expires_at.is_some_and(|expires_at| expires_at <= now);

        (!expired).then_some(self.text.as_str())
    }
}

pub fn parse_duration(input: &str) -> Result<Duration, String> {
    let invalid = || "pakai format seperti 30m, 2h, atau 1h30m".to_string();
    let (hours, rest) = input.split_once('h').unwrap_or(("0", input));
    let minutes = match rest {
        "" => "0",
        rest => rest.strip_suffix('m').ok_or_else(invalid)?,
    };

    let hours: u32 = hours.parse().map_err(|_| invalid())?;
    let minutes: u32 = minutes.parse().map_err(|_| invalid())?;
    let duration = Duration::from_secs(u64::from(hours) * 3600 + u64::from(minutes) * 60);

    if duration.is_zero() {
        Err(invalid())
    } else {
        Ok(duration)
    }
}

fn path() -> Result<PathBuf> {
    Ok(config::directory()?.join("control.json"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn durations_combine_hours_and_minutes() {
        assert_eq!(parse_duration("30m"), Ok(Duration::from_secs(1800)));
        assert_eq!(parse_duration("2h"), Ok(Duration::from_secs(7200)));
        assert_eq!(parse_duration("1h30m"), Ok(Duration::from_secs(5400)));

        for invalid in ["", "30", "0m", "h", "m", "-5m", "1m2h"] {
            assert!(parse_duration(invalid).is_err(), "{invalid} should be invalid");
        }
    }

    #[test]
    fn only_allowed_folders_have_a_public_name() {
        let mut control = Control::default();
        control.allow_project("/work/kairos".into(), None).unwrap();
        control
            .allow_project("/work/secret".into(), Some("sesuatu".into()))
            .unwrap();

        assert_eq!(control.project_name(Path::new("/work/kairos/agent")), Some("kairos"));
        assert_eq!(control.project_name(Path::new("/work/secret")), Some("sesuatu"));
        assert_eq!(control.project_name(Path::new("/work/kairos-client")), None);
        assert_eq!(control.project_name(Path::new("/work")), None);
    }

    #[test]
    fn notes_disappear_once_they_expire() {
        let note = Note::new(" lagi ngopi ", Some(Duration::from_secs(60))).unwrap();
        let now = SystemTime::now();

        assert_eq!(note.text_at(now), Some("lagi ngopi"));
        assert_eq!(note.text_at(now + Duration::from_secs(61)), None);
    }
}
