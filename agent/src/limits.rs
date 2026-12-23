use std::io::ErrorKind;
use std::path::PathBuf;
use std::{fs, io, process};

use anyhow::{Context, Result};
use jiff::Timestamp;
use serde::{Deserialize, Serialize};

use crate::config;
use crate::language::tr;

/// How much of the Claude subscription is used, as Claude Code last told its status line.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Limits {
    pub five_hour: Option<Window>,
    pub seven_day: Option<Window>,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Window {
    pub used_percentage: u8,
    pub resets_at: Timestamp,
}

#[derive(Deserialize)]
struct StatusLine {
    rate_limits: Option<RateLimits>,
}

#[derive(Deserialize)]
struct RateLimits {
    five_hour: Option<RateLimit>,
    seven_day: Option<RateLimit>,
}

#[derive(Deserialize)]
struct RateLimit {
    used_percentage: f64,
    resets_at: i64,
}

/// Records the limits from the status line input Claude Code sends on standard input.
pub fn record() -> Result<()> {
    let input: StatusLine = serde_json::from_reader(io::stdin().lock())?;
    let Some(reported) = input.rate_limits else {
        return Ok(());
    };
    let limits = read()?.updated(&reported)?;

    // Sessions can overlap, so each one writes its own draft before replacing the file...
    let path = path()?;
    let draft = path.with_extension(process::id().to_string());
    config::write_private(&draft, &serde_json::to_vec(&limits)?)?;
    fs::rename(draft, path)?;

    Ok(())
}

/// The windows that have not reset yet, or `None` when there are none.
pub fn current() -> Option<Limits> {
    read().ok()?.at(Timestamp::now())
}

impl Limits {
    fn updated(self, reported: &RateLimits) -> Result<Self> {
        let window = |limit: &Option<RateLimit>| limit.as_ref().map(Window::new).transpose();

        Ok(Self {
            five_hour: window(&reported.five_hour)?.or(self.five_hour),
            seven_day: window(&reported.seven_day)?.or(self.seven_day),
        })
    }

    fn at(self, now: Timestamp) -> Option<Self> {
        let limits = Self {
            five_hour: self.five_hour.filter(|window| window.resets_at > now),
            seven_day: self.seven_day.filter(|window| window.resets_at > now),
        };

        (limits != Self::default()).then_some(limits)
    }
}

impl Window {
    fn new(limit: &RateLimit) -> Result<Self> {
        Ok(Self {
            used_percentage: limit.used_percentage.round().clamp(0.0, 100.0) as u8,
            resets_at: Timestamp::from_second(limit.resets_at)?,
        })
    }
}

fn read() -> Result<Limits> {
    match fs::read(path()?) {
        // An unreadable file is replaced by the next update...
        Ok(contents) => Ok(serde_json::from_slice(&contents).unwrap_or_default()),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(Limits::default()),
        Err(error) => Err(error).with_context(|| {
            tr!(
                "could not read claude-limits.json",
                "tidak bisa membaca claude-limits.json"
            )
        }),
    }
}

fn path() -> Result<PathBuf> {
    Ok(config::directory()?.join("claude-limits.json"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reported(json: serde_json::Value) -> RateLimits {
        let input: StatusLine = serde_json::from_value(serde_json::json!({ "rate_limits": json })).unwrap();

        input.rate_limits.unwrap()
    }

    fn at(seconds: i64) -> Timestamp {
        Timestamp::from_second(seconds).unwrap()
    }

    #[test]
    fn a_missing_window_keeps_its_last_value() {
        let first = reported(serde_json::json!({
            "five_hour": { "used_percentage": 23.5, "resets_at": 100 },
            "seven_day": { "used_percentage": 41.2, "resets_at": 900 },
        }));
        let second = reported(serde_json::json!({ "five_hour": { "used_percentage": 30, "resets_at": 100 } }));

        let first = Limits::default().updated(&first).unwrap();
        let second = first.updated(&second).unwrap();

        assert_eq!(first.five_hour.unwrap().used_percentage, 24);
        assert_eq!(second.five_hour.unwrap().used_percentage, 30);
        assert_eq!(second.seven_day, first.seven_day);
    }

    #[test]
    fn a_window_disappears_once_it_resets() {
        let limits = Limits {
            five_hour: Some(Window {
                used_percentage: 23,
                resets_at: at(100),
            }),
            seven_day: Some(Window {
                used_percentage: 41,
                resets_at: at(900),
            }),
        };

        assert_eq!(limits.at(at(99)), Some(limits));
        assert_eq!(
            limits.at(at(100)),
            Some(Limits {
                five_hour: None,
                ..limits
            })
        );
        assert_eq!(limits.at(at(900)), None);
    }
}
