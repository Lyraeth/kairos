use std::path::{Path, PathBuf};
use std::{fs, io};

use anyhow::Result;
use jiff::{SignedDuration, Timestamp};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

use crate::config;
use crate::sensors::FocusedApp;

const EXPIRES_AFTER: SignedDuration = SignedDuration::from_mins(10);

/// A stretch of editor use that survives short trips to other apps, such as reading docs.
#[derive(Debug, Serialize, Deserialize)]
pub struct EditorUse {
    pub app: FocusedApp,
    pub since: Timestamp,
    seen_at: Timestamp,
}

/// What an editor's own extension says is open. File names are never part of it.
#[derive(Debug, Default, Serialize, Deserialize)]
pub struct EditorContext {
    editor: String,
    pub project: Option<PathBuf>,
    pub language: Option<String>,
}

/// Records what the editor extension sends on standard input.
pub fn record() -> Result<()> {
    let context: EditorContext = serde_json::from_reader(io::stdin().lock())?;

    config::write_private(&context_path()?, &serde_json::to_vec(&context)?)
}

/// The current stretch of editor use, continued by `focused` when an editor is in front.
pub fn current(focused: Option<FocusedApp>) -> Option<EditorUse> {
    let path = config::directory().ok()?.join("editor-use.json");
    let is_focused = focused.is_some();
    let current = next(read(&path), focused, Timestamp::now())?;

    if is_focused {
        let _ = serde_json::to_vec(&current).map(|contents| config::write_private(&path, &contents));
    }

    Some(current)
}

impl EditorUse {
    pub fn context(&self) -> Option<EditorContext> {
        read(&context_path().ok()?).filter(|context: &EditorContext| context.is_from(&self.app.id))
    }
}

impl EditorContext {
    fn is_from(&self, app_id: &str) -> bool {
        let id = app_id.to_lowercase();
        let is_vscode = self.editor.starts_with("vscode") && id.starts_with("code");

        !self.editor.is_empty() && (is_vscode || id.contains(&self.editor))
    }
}

fn next(previous: Option<EditorUse>, focused: Option<FocusedApp>, now: Timestamp) -> Option<EditorUse> {
    let previous = previous.filter(|previous| now.duration_since(previous.seen_at) < EXPIRES_AFTER);
    let Some(app) = focused else {
        return previous;
    };

    Some(EditorUse {
        app,
        since: previous.map_or(now, |previous| previous.since),
        seen_at: now,
    })
}

fn read<T: DeserializeOwned>(path: &Path) -> Option<T> {
    serde_json::from_slice(&fs::read(path).ok()?).ok()
}

fn context_path() -> Result<PathBuf> {
    Ok(config::directory()?.join("editor-context.json"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(minutes: i64) -> Timestamp {
        Timestamp::UNIX_EPOCH + SignedDuration::from_mins(minutes)
    }

    fn vscode() -> Option<FocusedApp> {
        Some(FocusedApp {
            id: "com.microsoft.VSCode.desktop".into(),
            name: "Visual Studio Code".into(),
            since: at(0),
        })
    }

    #[test]
    fn short_breaks_do_not_end_a_coding_stretch() {
        let started = next(None, vscode(), at(0));
        let reading_docs = next(started, None, at(9));
        let back = next(reading_docs, vscode(), at(9)).unwrap();

        assert_eq!(back.since, at(0));
        assert!(next(Some(back), None, at(19)).is_none());
    }

    #[test]
    fn other_apps_alone_are_not_coding() {
        assert!(next(None, None, at(0)).is_none());
    }

    #[test]
    fn a_context_only_describes_the_editor_that_sent_it() {
        let context = EditorContext {
            editor: "vscode".into(),
            ..EditorContext::default()
        };

        assert!(context.is_from("com.microsoft.VSCode.desktop"));
        assert!(context.is_from("code.desktop"));
        assert!(!context.is_from("cursor.desktop"));
        assert!(!context.is_from("jetbrains-rustrover-061b53c7.desktop"));
    }
}
