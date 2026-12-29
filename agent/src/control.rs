use std::collections::{BTreeMap, BTreeSet};
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};
use std::{fs, io};

use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};

use crate::config;
use crate::language::{Language, tr};
use crate::profile::Profile;
use crate::sensors::FocusedApp;

const NOTE_LIMIT: usize = 140;
const PROJECT_LIMIT: usize = 100;
const APP_LIMIT: usize = 100;
const EDITORS: [&str; 30] = [
    "clion64",
    "code",
    "code - insiders",
    "code_code",
    "codium",
    "com.microsoft.vscode",
    "com.visualstudio.code",
    "com.vscodium.codium",
    "cursor",
    "datagrip64",
    "dev.zed.zed",
    "devenv",
    "emacs",
    "goland64",
    "idea64",
    "notepad++",
    "nvim",
    "org.gnome.builder",
    "phpstorm64",
    "pycharm64",
    "rider64",
    "rubymine64",
    "rustrover64",
    "studio64",
    "sublime_text",
    "vim",
    "vscodium",
    "webstorm64",
    "windsurf",
    "zed",
];

/// What the owner chose to share, changed by the CLI and read by the running agent.
#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Control {
    pub language: Language,
    /// Unset until the owner chooses one, and the server then keeps its own.
    pub profile: Option<Profile>,
    pub paused: bool,
    pub music_hidden: bool,
    /// Shows Claude and Codex usage limits on the public page.
    pub shows_limits: bool,
    /// Shows how long the owner has been online today.
    pub shows_today: bool,
    /// Shows how many tokens Claude Code used today.
    pub shows_tokens: bool,
    /// Shows how many people are watching the page.
    pub shows_viewers: bool,
    pub note: Option<Note>,
    /// Project folders that may be named publicly, with the name to show.
    pub projects: BTreeMap<PathBuf, String>,
    /// Names those projects in rooms too, instead of only on the owner's own page.
    pub names_projects_in_rooms: bool,
    /// Apps that may be shown publicly, by the identifier GNOME gives them, or the name of their program on Windows.
    pub apps: BTreeMap<String, AllowedApp>,
    /// Shows every app that is not hidden, instead of only the allowed ones.
    pub shows_all_apps: bool,
    /// Lowercase names of apps that are never shown.
    pub hidden_apps: BTreeSet<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AllowedApp {
    pub name: String,
    pub is_editor: bool,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Note {
    text: String,
    expires_at: Option<SystemTime>,
}

impl Control {
    pub fn load() -> Result<Self> {
        match fs::read(path()?) {
            Ok(contents) => serde_json::from_slice(&contents)
                .with_context(|| tr!("control.json is not valid", "control.json tidak valid")),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(Self::default()),
            Err(error) => {
                Err(error).with_context(|| tr!("could not read control.json", "tidak bisa membaca control.json"))
            }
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
            .with_context(|| tr!("this folder needs a --name", "folder ini perlu --name"))?;
        let name = name.trim();
        ensure!(
            !name.is_empty(),
            tr!("the project name is empty", "nama project kosong")
        );
        ensure!(
            name.chars().count() <= PROJECT_LIMIT,
            tr!(
                "the project name can have at most {PROJECT_LIMIT} characters",
                "nama project maksimal {PROJECT_LIMIT} karakter"
            )
        );
        self.projects.insert(folder, name.into());

        Ok(())
    }

    pub fn allow_app(&mut self, id: String, name: &str, is_editor: bool) -> Result<()> {
        let name = name.trim();
        ensure!(!name.is_empty(), tr!("the app name is empty", "nama aplikasi kosong"));
        ensure!(
            name.chars().count() <= APP_LIMIT,
            tr!(
                "the app name can have at most {APP_LIMIT} characters",
                "nama aplikasi maksimal {APP_LIMIT} karakter"
            )
        );
        let name = name.into();
        self.apps.insert(id, AllowedApp { name, is_editor });

        Ok(())
    }

    pub fn hide_app(&mut self, name: &str) {
        self.hidden_apps.insert(name.trim().to_lowercase());
    }

    pub fn unhide_app(&mut self, name: &str) {
        self.hidden_apps.remove(&name.trim().to_lowercase());
    }

    /// How to show an app publicly, or `None` when it must stay private.
    pub fn public_app(&self, focused: &FocusedApp) -> Option<AllowedApp> {
        let allowed = self.apps.get(&focused.id).cloned();
        let app = allowed.or_else(|| {
            self.shows_all_apps.then(|| AllowedApp {
                name: focused.name.chars().take(APP_LIMIT).collect(),
                is_editor: is_known_editor(&focused.id),
            })
        })?;
        let is_hidden = [&app.name, &focused.name]
            .iter()
            .any(|name| self.hidden_apps.contains(&name.to_lowercase()));

        (!is_hidden).then_some(app)
    }

    /// The public name for a folder, or `None` when it must stay private.
    pub fn project_name(&self, folder: &Path) -> Option<&str> {
        folder
            .ancestors()
            .find_map(|ancestor| {
                self.projects
                    .iter()
                    .find(|(allowed, _)| is_same_folder(allowed, ancestor))
            })
            .map(|(_, name)| name.as_str())
    }
}

/// The full address of a folder that exists, as other programs write it.
pub fn real_folder(folder: &Path) -> io::Result<PathBuf> {
    let folder = fs::canonicalize(folder)?;
    // Windows answers with a prefix that editors and AI tools leave out...
    let plain = folder
        .to_str()
        .and_then(|folder| folder.strip_prefix(r"\\?\"))
        .filter(|folder| cfg!(windows) && !folder.starts_with("UNC"));

    Ok(plain.map_or_else(|| folder.clone(), PathBuf::from))
}

/// Windows ignores case, and programs there disagree about it.
fn is_same_folder(one: &Path, other: &Path) -> bool {
    let lowercase = |folder: &Path| PathBuf::from(folder.to_string_lossy().to_lowercase());

    one == other || (cfg!(windows) && lowercase(one) == lowercase(other))
}

impl Note {
    pub fn new(text: &str, lasts: Option<Duration>) -> Result<Self> {
        let text = text.trim();
        ensure!(
            !text.is_empty(),
            tr!("the status message is empty", "pesan status kosong")
        );
        ensure!(
            text.chars().count() <= NOTE_LIMIT,
            tr!(
                "the status message can have at most {NOTE_LIMIT} characters",
                "pesan status maksimal {NOTE_LIMIT} karakter"
            )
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

fn is_known_editor(id: &str) -> bool {
    let id = id.to_lowercase();
    let id = id.trim_end_matches(".desktop");

    EDITORS.contains(&id) || (id.starts_with("jetbrains-") && id != "jetbrains-toolbox")
}

pub fn parse_duration(input: &str) -> Result<Duration, String> {
    let invalid = || {
        tr!(
            "use a format like 30m, 2h, or 1h30m",
            "pakai format seperti 30m, 2h, atau 1h30m"
        )
    };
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

    #[cfg(windows)]
    #[test]
    fn folders_match_however_a_program_writes_them() {
        let mut control = Control::default();
        control.allow_project(r"C:\Work\Kairos".into(), None).unwrap();

        for folder in [r"c:\work\kairos\agent", "C:/Work/Kairos"] {
            assert_eq!(control.project_name(Path::new(folder)), Some("Kairos"));
        }
        let folder = real_folder(Path::new(r"C:\windows")).unwrap();
        assert!(!folder.to_string_lossy().starts_with(r"\\"));
    }

    fn focused(id: &str, name: &str) -> FocusedApp {
        FocusedApp {
            id: id.into(),
            name: name.into(),
            since: jiff::Timestamp::UNIX_EPOCH,
        }
    }

    #[test]
    fn apps_stay_private_until_allowed_or_shown_automatically() {
        let chrome = focused("google-chrome.desktop", "Google Chrome");
        let mut control = Control::default();
        assert_eq!(control.public_app(&chrome), None);

        control.shows_all_apps = true;
        assert_eq!(control.public_app(&chrome).unwrap().name, "Google Chrome");
        assert!(!control.public_app(&chrome).unwrap().is_editor);
    }

    #[test]
    fn hiding_wins_over_every_way_of_showing_an_app() {
        let chrome = focused("google-chrome.desktop", "Google Chrome");
        let mut control = Control {
            shows_all_apps: true,
            ..Control::default()
        };
        control.allow_app(chrome.id.clone(), "Browser", false).unwrap();

        control.hide_app("google chrome");
        assert_eq!(control.public_app(&chrome), None);

        control.unhide_app("Google Chrome");
        assert_eq!(control.public_app(&chrome).unwrap().name, "Browser");
    }

    #[test]
    fn common_editors_are_recognised() {
        assert!(is_known_editor("com.microsoft.VSCode.desktop"));
        assert!(is_known_editor("jetbrains-rustrover-061b53c7.desktop"));
        assert!(!is_known_editor("jetbrains-toolbox.desktop"));
        assert!(!is_known_editor("google-chrome.desktop"));
    }

    #[test]
    fn notes_disappear_once_they_expire() {
        let note = Note::new(" lagi ngopi ", Some(Duration::from_secs(60))).unwrap();
        let now = SystemTime::now();

        assert_eq!(note.text_at(now), Some("lagi ngopi"));
        assert_eq!(note.text_at(now + Duration::from_secs(61)), None);
    }
}
