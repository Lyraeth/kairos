use std::io::ErrorKind;
use std::path::PathBuf;
use std::{fs, io, process};

use anyhow::{Context, Result};
use jiff::Timestamp;
use serde::{Deserialize, Serialize};

use crate::config;
use crate::language::tr;
use crate::pace;

/// How much of the Claude subscription is used, as Claude Code last told its status line.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Limits {
    pub five_hour: Option<Window>,
    pub seven_day: Option<Window>,
    /// How many points the 5-hour window rose since the last prompt, worked out when read.
    #[serde(default)]
    pub gained_since_prompt: Option<u8>,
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
    let limits = read()?.updated(&reported, Timestamp::now())?;

    replace(path()?, &limits)?;

    limits.five_hour.map_or(Ok(()), pace::record)
}

/// Remembers the 5-hour window as it is when a prompt is sent.
pub fn mark_prompt() -> Result<()> {
    match read()?.five_hour {
        Some(window) => replace(prompt_path()?, &window),
        None => Ok(()),
    }
}

/// The windows that have not reset yet, or `None` when there are none.
pub fn current() -> Option<Limits> {
    let now = Timestamp::now();
    let limits = read().ok()?.at(now)?;
    let at_prompt = read_prompt();

    Some(Limits {
        gained_since_prompt: limits
            .five_hour
            .and_then(|window| window.gained_since(&at_prompt?, now)),
        ..limits
    })
}

impl Limits {
    fn updated(self, reported: &RateLimits, now: Timestamp) -> Result<Self> {
        let window = |limit: &Option<RateLimit>| limit.as_ref().map(Window::new).transpose();

        // An idle session can repeat an old number after another session has reported a newer one...
        let five_hour = window(&reported.five_hour)?.filter(|window| !window.is_outdated(self.five_hour, now));

        Ok(Self {
            five_hour: five_hour.or(self.five_hour),
            seven_day: window(&reported.seven_day)?.or(self.seven_day),
            gained_since_prompt: None,
        })
    }

    fn at(self, now: Timestamp) -> Option<Self> {
        let limits = Self {
            five_hour: self.five_hour.filter(|window| window.resets_at > now),
            seven_day: self.seven_day.filter(|window| window.resets_at > now),
            gained_since_prompt: None,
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

    fn is_outdated(&self, latest: Option<Self>, now: Timestamp) -> bool {
        self.resets_at <= now
            || latest.is_some_and(|latest| {
                latest.resets_at == self.resets_at && latest.used_percentage > self.used_percentage
            })
    }

    /// The rise since a prompt, or `None` when there is none. A window that reset after the prompt started from zero.
    fn gained_since(&self, at_prompt: &Self, now: Timestamp) -> Option<u8> {
        let before = if at_prompt.resets_at > now {
            at_prompt.used_percentage
        } else {
            0
        };

        Some(self.used_percentage.saturating_sub(before)).filter(|gained| *gained > 0)
    }
}

/// Sessions can overlap, so each one writes its own draft before replacing the file.
pub fn replace(path: PathBuf, contents: &impl Serialize) -> Result<()> {
    let draft = path.with_extension(process::id().to_string());
    config::write_private(&draft, &serde_json::to_vec(contents)?)?;
    fs::rename(draft, path)?;

    Ok(())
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

fn read_prompt() -> Option<Window> {
    serde_json::from_slice(&fs::read(prompt_path().ok()?).ok()?).ok()
}

fn prompt_path() -> Result<PathBuf> {
    Ok(config::directory()?.join("claude-prompt.json"))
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

        let first = Limits::default().updated(&first, at(0)).unwrap();
        let second = first.updated(&second, at(0)).unwrap();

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
            gained_since_prompt: None,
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

    #[test]
    fn an_outdated_five_hour_number_is_ignored() {
        let report = |used: u8, resets_at: i64| {
            reported(serde_json::json!({ "five_hour": { "used_percentage": used, "resets_at": resets_at } }))
        };
        let latest = Limits::default().updated(&report(30, 100), at(0)).unwrap();
        let used_after = |report: RateLimits, now: i64| {
            let limits = latest.updated(&report, at(now)).unwrap();

            limits.five_hour.unwrap().used_percentage
        };

        assert_eq!(used_after(report(20, 100), 50), 30);
        assert_eq!(used_after(report(90, 40), 50), 30);
        assert_eq!(used_after(report(2, 200), 150), 2);
    }

    #[test]
    fn the_rise_since_a_prompt_starts_over_when_the_window_resets() {
        let window = |used_percentage: u8, resets_at: i64| Window {
            used_percentage,
            resets_at: at(resets_at),
        };
        let at_prompt = window(12, 100);

        assert_eq!(window(15, 100).gained_since(&at_prompt, at(50)), Some(3));
        assert_eq!(window(12, 100).gained_since(&at_prompt, at(50)), None);
        assert_eq!(window(4, 200).gained_since(&at_prompt, at(150)), Some(4));
    }
}
