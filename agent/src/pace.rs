use std::fs;
use std::path::PathBuf;

use anyhow::Result;
use jiff::{SignedDuration, Timestamp};
use serde::{Deserialize, Serialize};

use crate::config;
use crate::limits::{self, Window};

pub const WINDOW_LENGTH: SignedDuration = SignedDuration::from_hours(5);
const LOOKS_BACK: SignedDuration = SignedDuration::from_hours(1);
/// A shorter stretch says too little about what comes next.
const ESTIMATES_AFTER: SignedDuration = SignedDuration::from_mins(10);

/// Each rise of the running 5-hour window. It stays on this computer and is never part of a report.
#[derive(Debug, PartialEq, Serialize, Deserialize)]
struct History {
    resets_at: Timestamp,
    points: Vec<Point>,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
struct Point {
    at: Timestamp,
    used_percentage: u8,
}

/// How fast the 5-hour window has been filling up lately.
#[derive(Debug, PartialEq)]
pub struct Pace {
    pub gained: u8,
    /// At most an hour, and less when the window or the history is younger.
    pub over: SignedDuration,
    pub outlook: Option<Outlook>,
}

#[derive(Debug, PartialEq)]
pub enum Outlook {
    RunsOutAt(Timestamp),
    LastsUntilReset,
}

/// Adds the window to the history if it rose.
pub fn record(window: Window) -> Result<()> {
    let previous = read();
    let next = History::next(previous.as_ref(), window, Timestamp::now());

    match next {
        Some(history) => limits::replace(path()?, &history),
        None => Ok(()),
    }
}

/// The pace of a running window, or `None` when it has not risen lately.
pub fn current(window: Window) -> Option<Pace> {
    read()?.pace(window, Timestamp::now())
}

/// When a running window rose and to what percentage, oldest first.
pub fn rises(window: Window) -> Vec<(Timestamp, u8)> {
    read()
        .filter(|history| history.covers(window, Timestamp::now()))
        .map_or_else(Vec::new, |history| {
            let rises = history.points.iter().map(|point| (point.at, point.used_percentage));

            rises.collect()
        })
}

impl History {
    /// The history with the window added, or `None` when it already has it.
    fn next(previous: Option<&Self>, window: Window, now: Timestamp) -> Option<Self> {
        let mut points = previous
            .filter(|history| history.covers(window, now))
            .map_or_else(Vec::new, |history| history.points.clone());

        if points
            .last()
            .is_some_and(|point| point.used_percentage == window.used_percentage)
        {
            return None;
        }
        points.push(Point {
            at: now,
            used_percentage: window.used_percentage,
        });

        Some(Self {
            resets_at: window.resets_at,
            points,
        })
    }

    /// Usage only drops when another window has started, even before the old one was due to reset.
    fn covers(&self, window: Window, now: Timestamp) -> bool {
        self.resets_at > now
            && self
                .points
                .last()
                .is_some_and(|point| point.used_percentage <= window.used_percentage)
    }

    fn pace(&self, window: Window, now: Timestamp) -> Option<Pace> {
        if !self.covers(window, now) {
            return None;
        }

        let from = now - LOOKS_BACK;
        let started_at = window.resets_at - WINDOW_LENGTH;
        let (since, before) = if started_at >= from {
            (started_at, 0)
        } else {
            let earlier = self.points.iter().rev().find(|point| point.at <= from);
            let point = earlier.or(self.points.first())?;

            (point.at.max(from), point.used_percentage)
        };
        let gained = window.used_percentage.saturating_sub(before);
        let over = now.duration_since(since);

        (gained > 0).then(|| Pace {
            gained,
            over,
            outlook: (over >= ESTIMATES_AFTER).then(|| Outlook::new(window, gained, over, now)),
        })
    }
}

impl Outlook {
    fn new(window: Window, gained: u8, over: SignedDuration, now: Timestamp) -> Self {
        let left = i64::from(100 - window.used_percentage.min(100));
        let runs_out_at = now + SignedDuration::from_secs(over.as_secs() * left / i64::from(gained));

        if runs_out_at < window.resets_at {
            Self::RunsOutAt(runs_out_at)
        } else {
            Self::LastsUntilReset
        }
    }
}

fn read() -> Option<History> {
    serde_json::from_slice(&fs::read(path().ok()?).ok()?).ok()
}

fn path() -> Result<PathBuf> {
    Ok(config::directory()?.join("claude-pace.json"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(minutes: i64) -> Timestamp {
        Timestamp::UNIX_EPOCH + SignedDuration::from_mins(minutes)
    }

    /// A window that runs from minute 0 to 300.
    fn window(used_percentage: u8) -> Window {
        Window {
            used_percentage,
            resets_at: at(300),
        }
    }

    fn history(points: &[(i64, u8)]) -> History {
        let points = points.iter().map(|&(minutes, used_percentage)| Point {
            at: at(minutes),
            used_percentage,
        });

        History {
            resets_at: at(300),
            points: points.collect(),
        }
    }

    #[test]
    fn only_rises_are_kept_and_a_new_window_starts_over() {
        let first = History::next(None, window(10), at(20)).unwrap();
        assert_eq!(first, history(&[(20, 10)]));
        assert_eq!(History::next(Some(&first), window(10), at(30)), None);

        let second = History::next(Some(&first), window(12), at(40)).unwrap();
        assert_eq!(second, history(&[(20, 10), (40, 12)]));

        let after_reset = Window {
            used_percentage: 30,
            resets_at: at(620),
        };
        assert_eq!(
            History::next(Some(&second), after_reset, at(330)).unwrap().points.len(),
            1
        );
        assert_eq!(History::next(Some(&second), window(2), at(50)).unwrap().points.len(), 1);
    }

    #[test]
    fn the_last_hour_counts_from_the_usage_an_hour_ago() {
        let pace = history(&[(20, 10), (90, 20), (150, 40)])
            .pace(window(40), at(180))
            .unwrap();

        assert_eq!((pace.gained, pace.over), (20, SignedDuration::from_hours(1)));
        assert_eq!(history(&[(20, 10)]).pace(window(10), at(180)), None);
    }

    #[test]
    fn a_young_window_counts_from_zero_and_a_young_history_from_its_first_point() {
        let young_window = history(&[(20, 5)]).pace(window(8), at(30)).unwrap();
        let young_history = history(&[(150, 40)]).pace(window(43), at(165)).unwrap();

        assert_eq!(
            (young_window.gained, young_window.over),
            (8, SignedDuration::from_mins(30))
        );
        assert_eq!(
            (young_history.gained, young_history.over),
            (3, SignedDuration::from_mins(15))
        );
    }

    #[test]
    fn the_outlook_compares_the_pace_with_the_reset() {
        let outlook =
            |points: &[(i64, u8)], used: u8, now: i64| history(points).pace(window(used), at(now)).unwrap().outlook;

        assert_eq!(outlook(&[(100, 40)], 70, 180), Some(Outlook::RunsOutAt(at(240))));
        assert_eq!(outlook(&[(100, 40)], 50, 180), Some(Outlook::LastsUntilReset));
        assert_eq!(outlook(&[(175, 40)], 70, 180), None);
    }
}
