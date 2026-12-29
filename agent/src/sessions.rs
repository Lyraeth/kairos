use std::cmp::Reverse;
use std::path::{Path, PathBuf};
use std::{env, fs, io, process};

use anyhow::{Context, Result, ensure};
use clap::ValueEnum;
use jiff::{SignedDuration, Timestamp};
use serde::{Deserialize, Serialize};

use crate::config;
use crate::language::tr;
use crate::limits;

const WORKING_EXPIRES_AFTER: SignedDuration = SignedDuration::from_mins(15);
const WAITING_EXPIRES_AFTER: SignedDuration = SignedDuration::from_mins(10);

/// An AI coding tool whose hooks tell kairos what it is doing.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize, ValueEnum)]
#[serde(rename_all = "lowercase")]
pub enum Tool {
    #[default]
    Claude,
    Codex,
}

/// One session of a tool, as last seen by its hooks. Prompts and file names are never stored.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Session {
    /// Hooks that ran before other tools were supported left this out.
    #[serde(default)]
    pub tool: Tool,
    pub project: PathBuf,
    pub activity: Activity,
    pub since: Timestamp,
    pub started_at: Timestamp,
    pub updated_at: Timestamp,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Activity {
    Working,
    Permission,
    /// Older hooks used this for both permission requests and stopped sessions.
    Waiting,
    Idle,
}

#[derive(Deserialize)]
struct Event {
    session_id: String,
    hook_event_name: String,
    cwd: PathBuf,
}

/// Records the hook event a tool sends on standard input.
pub fn record(tool: Tool) -> Result<()> {
    let event: Event = serde_json::from_reader(io::stdin().lock())?;
    let path = session_path(&event.session_id)?;

    if tool == Tool::Claude && event.hook_event_name == "UserPromptSubmit" {
        // The session matters more than the limits...
        let _ = limits::mark_prompt();
    }

    if event.hook_event_name == "SessionEnd" {
        return match fs::remove_file(path) {
            Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error.into()),
            _ => Ok(()),
        };
    }

    let Some(activity) = activity_after(&event.hook_event_name) else {
        return Ok(());
    };
    // Claude Code passes this on to the tools it starts, so it says nothing about theirs...
    let claude_project = env::var_os("CLAUDE_PROJECT_DIR").filter(|_| tool == Tool::Claude);
    let project = claude_project.map_or(event.cwd, PathBuf::from);
    let session = Session::next(read(&path).ok(), tool, project, activity, Timestamp::now());

    // Hooks can overlap, so each one writes its own draft before replacing the file...
    let draft = path.with_extension(process::id().to_string());
    config::write_private(&draft, &serde_json::to_vec(&session)?)?;
    fs::rename(draft, path)?;

    Ok(())
}

/// Sessions that are still active, the one to show first.
pub fn active() -> Vec<Session> {
    let now = Timestamp::now();
    let files = directory().and_then(|directory| Ok(fs::read_dir(directory)?));
    let mut sessions: Vec<_> = files
        .into_iter()
        .flatten()
        .filter_map(|file| {
            let path = file.ok()?.path();
            // A concurrent hook may still be writing a temporary copy.
            if path.extension()? != "json" {
                return None;
            }
            let session = read(&path).ok()?;

            if session.is_active(now) {
                return Some(session);
            }

            let _ = fs::remove_file(path);
            None
        })
        .collect();

    sessions.sort_by_key(|session| (session.activity, Reverse(session.since)));
    sessions
}

impl Session {
    fn next(previous: Option<Self>, tool: Tool, project: PathBuf, activity: Activity, now: Timestamp) -> Self {
        let previous = previous.filter(|session| session.is_active(now));

        Self {
            tool,
            project,
            activity,
            since: previous
                .as_ref()
                .filter(|session| session.activity == activity)
                .map_or(now, |session| session.since),
            started_at: previous.map_or(now, |session| session.started_at),
            updated_at: now,
        }
    }

    fn is_active(&self, now: Timestamp) -> bool {
        let expires_after = match self.activity {
            Activity::Working => WORKING_EXPIRES_AFTER,
            Activity::Permission | Activity::Waiting | Activity::Idle => WAITING_EXPIRES_AFTER,
        };

        now.duration_since(self.updated_at) < expires_after
    }
}

impl Tool {
    /// The name on the page.
    pub fn name(self) -> &'static str {
        match self {
            Self::Claude => "Claude",
            Self::Codex => "Codex",
        }
    }

    /// Where the tool keeps its settings.
    pub fn home(self) -> Result<PathBuf> {
        let (variable, folder) = match self {
            Self::Claude => ("CLAUDE_CONFIG_DIR", ".claude"),
            Self::Codex => ("CODEX_HOME", ".codex"),
        };

        env::var_os(variable)
            .map(PathBuf::from)
            .or_else(|| Some(env::home_dir()?.join(folder)))
            .with_context(|| {
                tr!(
                    "the settings folder of {} was not found",
                    "folder pengaturan {} tidak ditemukan";
                    self.name()
                )
            })
    }
}

fn activity_after(event: &str) -> Option<Activity> {
    match event {
        "UserPromptSubmit" | "PostToolUse" | "PostToolUseFailure" => Some(Activity::Working),
        "PermissionRequest" => Some(Activity::Permission),
        "Stop" | "StopFailure" | "Interrupt" => Some(Activity::Idle),
        _ => None,
    }
}

fn read(path: &Path) -> Result<Session> {
    Ok(serde_json::from_slice(&fs::read(path)?)?)
}

fn session_path(id: &str) -> Result<PathBuf> {
    let is_safe = !id.is_empty()
        && id
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || character == '-');
    ensure!(is_safe, tr!("invalid session_id", "session_id tidak valid"));

    let directory = directory()?;
    fs::create_dir_all(&directory)
        .with_context(|| tr!("could not create the session folder", "tidak bisa membuat folder sesi"))?;

    Ok(directory.join(format!("{id}.json")))
}

fn directory() -> Result<PathBuf> {
    // Named before other tools were supported...
    Ok(config::directory()?.join("claude-sessions"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(minutes: i64) -> Timestamp {
        Timestamp::UNIX_EPOCH + SignedDuration::from_mins(minutes)
    }

    fn next(previous: Option<Session>, activity: Activity, minutes: i64) -> Session {
        Session::next(previous, Tool::Codex, "/work/kairos".into(), activity, at(minutes))
    }

    #[test]
    fn only_a_permission_request_means_the_tool_needs_approval() {
        assert_eq!(activity_after("PermissionRequest"), Some(Activity::Permission));
        for event in ["Stop", "StopFailure", "Interrupt"] {
            assert_eq!(activity_after(event), Some(Activity::Idle));
        }
        for event in ["UserPromptSubmit", "PostToolUse", "PostToolUseFailure"] {
            assert_eq!(activity_after(event), Some(Activity::Working));
        }
        for activity in [Activity::Permission, Activity::Idle] {
            let session = next(None, activity, 0);
            assert!(session.is_active(at(9)));
            assert!(!session.is_active(at(10)));
        }
    }

    #[test]
    fn repeated_activity_keeps_its_start_time() {
        let working = next(None, Activity::Working, 0);
        let still_working = next(Some(working), Activity::Working, 5);
        let waiting = next(Some(still_working.clone()), Activity::Waiting, 8);

        assert_eq!(still_working.since, at(0));
        assert_eq!(waiting.since, at(8));
        assert_eq!(waiting.started_at, at(0));
    }

    #[test]
    fn a_quiet_session_expires_and_starts_over() {
        let working = next(None, Activity::Working, 0);

        assert!(working.is_active(at(14)));
        assert!(!working.is_active(at(15)));
        assert_eq!(next(Some(working), Activity::Working, 60).started_at, at(60));
    }

    #[test]
    fn sessions_without_a_tool_are_claude() {
        let mut session = serde_json::to_value(next(None, Activity::Working, 0)).unwrap();
        session.as_object_mut().unwrap().remove("tool");

        assert_eq!(serde_json::from_value::<Session>(session).unwrap().tool, Tool::Claude);
    }

    #[test]
    fn session_ids_cannot_escape_the_directory() {
        assert!(session_path("../config").is_err());
        assert!(session_path("").is_err());
    }
}
