use std::fs;

use anyhow::Result;
use jiff::{SignedDuration, Timestamp};
use serde::{Deserialize, Serialize};

use crate::config;

const EXPIRES_AFTER: SignedDuration = SignedDuration::from_mins(10);

/// A stretch of editor use that survives short trips to other apps, such as reading docs.
#[derive(Debug, PartialEq, Serialize, Deserialize)]
struct Use {
    since: Timestamp,
    seen_at: Timestamp,
}

/// When the current stretch of editor use began, if there is one.
pub fn active_since(is_focused: bool) -> Option<Timestamp> {
    let path = config::directory().ok()?.join("editor-use.json");
    let previous = fs::read(&path)
        .ok()
        .and_then(|contents| serde_json::from_slice(&contents).ok());
    let current = next(previous, is_focused, Timestamp::now())?;

    if is_focused {
        let _ = save(&path, &current);
    }

    Some(current.since)
}

fn next(previous: Option<Use>, is_focused: bool, now: Timestamp) -> Option<Use> {
    let previous = previous.filter(|previous| now.duration_since(previous.seen_at) < EXPIRES_AFTER);

    if !is_focused {
        return previous;
    }

    Some(Use {
        since: previous.map_or(now, |previous| previous.since),
        seen_at: now,
    })
}

fn save(path: &std::path::Path, current: &Use) -> Result<()> {
    config::write_private(path, &serde_json::to_vec(current)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(minutes: i64) -> Timestamp {
        Timestamp::UNIX_EPOCH + SignedDuration::from_mins(minutes)
    }

    #[test]
    fn short_breaks_do_not_end_a_coding_stretch() {
        let started = next(None, true, at(0));
        let reading_docs = next(started, false, at(9));
        let back = next(reading_docs, true, at(9)).unwrap();

        assert_eq!(back.since, at(0));
        assert_eq!(next(Some(back), false, at(19)), None);
    }

    #[test]
    fn other_apps_alone_are_not_coding() {
        assert_eq!(next(None, false, at(0)), None);
    }
}
