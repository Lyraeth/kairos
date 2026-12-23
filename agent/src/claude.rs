use std::path::{Path, PathBuf};
use std::{env, fs, io, process};

use anyhow::{Context, Result, ensure};
use jiff::{SignedDuration, Timestamp};
use serde::{Deserialize, Serialize};

use crate::config;
use crate::language::tr;

const WORKING_EXPIRES_AFTER: SignedDuration = SignedDuration::from_mins(15);
const WAITING_EXPIRES_AFTER: SignedDuration = SignedDuration::from_mins(10);

/// One Claude Code session, as last seen by its hooks. Prompts and file names are never stored.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Session {
    pub project: PathBuf,
    pub activity: Activity,
    pub since: Timestamp,
    pub started_at: Timestamp,
    pub updated_at: Timestamp,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Activity {
    Working,
    Waiting,
}

#[derive(Deserialize)]
struct Event {
    session_id: String,
    hook_event_name: String,
    cwd: PathBuf,
}

/// Records the hook event Claude Code sends on standard input.
pub fn record() -> Result<()> {
    let event: Event = serde_json::from_reader(io::stdin().lock())?;
    let path = session_path(&event.session_id)?;

    if event.hook_event_name == "SessionEnd" {
        return match fs::remove_file(path) {
            Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error.into()),
            _ => Ok(()),
        };
    }

    let Some(activity) = activity_after(&event.hook_event_name) else {
        return Ok(());
    };
    let project = env::var_os("CLAUDE_PROJECT_DIR").map_or(event.cwd, PathBuf::from);
    let session = Session::next(read(&path).ok(), project, activity, Timestamp::now());

    // Hooks can overlap, so each one writes its own draft before replacing the file...
    let draft = path.with_extension(process::id().to_string());
    config::write_private(&draft, &serde_json::to_vec(&session)?)?;
    fs::rename(draft, path)?;

    Ok(())
}

/// Sessions that are still active, the one to show first.
pub fn sessions() -> Vec<Session> {
    let now = Timestamp::now();
    let files = directory().and_then(|directory| Ok(fs::read_dir(directory)?));
    let mut sessions: Vec<_> = files
        .into_iter()
        .flatten()
        .filter_map(|file| {
            let path = file.ok()?.path();
            let session = read(&path).ok()?;

            if session.is_active(now) {
                return Some(session);
            }

            let _ = fs::remove_file(path);
            None
        })
        .collect();

    sessions.sort_by_key(|session| (session.activity == Activity::Waiting, -session.since.as_second()));
    sessions
}

impl Session {
    fn next(previous: Option<Self>, project: PathBuf, activity: Activity, now: Timestamp) -> Self {
        let previous = previous.filter(|session| session.is_active(now));

        Self {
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
            Activity::Waiting => WAITING_EXPIRES_AFTER,
        };

        now.duration_since(self.updated_at) < expires_after
    }
}

/// Where Claude Code keeps its settings and transcripts.
pub fn home() -> Result<PathBuf> {
    env::var_os("CLAUDE_CONFIG_DIR")
        .map(PathBuf::from)
        .or_else(|| Some(env::home_dir()?.join(".claude")))
        .with_context(|| {
            tr!(
                "Claude Code's folder was not found",
                "folder Claude Code tidak ditemukan"
            )
        })
}

fn activity_after(event: &str) -> Option<Activity> {
    match event {
        "UserPromptSubmit" | "PostToolUse" | "PostToolUseFailure" => Some(Activity::Working),
        "PermissionRequest" | "Stop" | "StopFailure" | "Interrupt" => Some(Activity::Waiting),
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
    Ok(config::directory()?.join("claude-sessions"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(minutes: i64) -> Timestamp {
        Timestamp::UNIX_EPOCH + SignedDuration::from_mins(minutes)
    }

    fn next(previous: Option<Session>, activity: Activity, minutes: i64) -> Session {
        Session::next(previous, "/work/kairos".into(), activity, at(minutes))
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
    fn session_ids_cannot_escape_the_directory() {
        assert!(session_path("../config").is_err());
        assert!(session_path("").is_err());
    }
}
