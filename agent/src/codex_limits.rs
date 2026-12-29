use std::collections::HashMap;
use std::mem;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use jiff::{SignedDuration, Timestamp};
use serde::Deserialize;

use crate::limits::{Limits, Window};
use crate::sessions::Tool;
use crate::transcripts;

/// Only keep the latest account readings and file positions, never conversation content.
#[derive(Default)]
pub struct Reader {
    offsets: HashMap<PathBuf, u64>,
    five_hour: Option<(Timestamp, Window)>,
    seven_day: Option<(Timestamp, Window)>,
}

#[derive(Deserialize)]
struct Event {
    timestamp: Timestamp,
    r#type: String,
    payload: Payload,
}

#[derive(Deserialize)]
struct Payload {
    r#type: String,
    rate_limits: RateLimits,
}

#[derive(Deserialize)]
struct RateLimits {
    limit_id: Option<String>,
    primary: Option<Reading>,
    secondary: Option<Reading>,
}

#[derive(Deserialize)]
struct Reading {
    window_minutes: Option<u32>,
    used_percent: f64,
    resets_at: Option<i64>,
}

impl Reader {
    pub fn current(&mut self) -> Option<Limits> {
        self.refresh(&Tool::Codex.home().ok()?.join("sessions"), Timestamp::now())
    }

    fn refresh(&mut self, folder: &Path, now: Timestamp) -> Option<Limits> {
        let start = SystemTime::try_from(now - SignedDuration::from_hours(7 * 24)).ok()?;
        let offsets = mem::take(&mut self.offsets);
        self.offsets = transcripts::read_new(folder, start, offsets, |line| {
            if std::str::from_utf8(line).is_ok_and(|line| line.contains(r#""rate_limits""#)) {
                self.record(line);
            }
        });

        Limits {
            five_hour: self.five_hour.map(|(_, window)| window),
            seven_day: self.seven_day.map(|(_, window)| window),
            gained_since_prompt: None,
        }
        .at(now)
    }

    fn record(&mut self, line: &[u8]) {
        let Ok(event) = serde_json::from_slice::<Event>(line) else {
            return;
        };
        let limits = event.payload.rate_limits;
        if event.r#type != "event_msg"
            || event.payload.r#type != "token_count"
            || limits.limit_id.as_deref().is_some_and(|id| id != "codex")
        {
            return;
        }

        for reading in [limits.primary, limits.secondary].into_iter().flatten() {
            let latest = match reading.window_minutes {
                Some(300) => &mut self.five_hour,
                Some(10_080) => &mut self.seven_day,
                _ => continue,
            };
            let Some(resets_at) = reading
                .resets_at
                .and_then(|seconds| Timestamp::from_second(seconds).ok())
            else {
                continue;
            };
            let used_percentage = reading.used_percent.round().clamp(0.0, 100.0) as u8;
            if resets_at <= event.timestamp
                || latest.is_some_and(|(at, previous)| {
                    at > event.timestamp || (at == event.timestamp && previous.used_percentage >= used_percentage)
                })
            {
                continue;
            }
            *latest = Some((
                event.timestamp,
                Window {
                    used_percentage,
                    resets_at,
                },
            ));
        }
    }
}

#[cfg(test)]
mod tests {
    use std::fs::{self, File};
    use std::io::Write;

    use super::*;

    fn event(seconds: i64, used: f64) -> String {
        serde_json::json!({
            "timestamp": Timestamp::from_second(seconds).unwrap(),
            "type": "event_msg",
            "payload": { "type": "token_count", "rate_limits": {
                "limit_id": "codex",
                "primary": { "used_percent": used, "window_minutes": 300, "resets_at": 500 },
                "secondary": { "used_percent": 70, "window_minutes": 10080, "resets_at": 1000 },
            }}
        })
        .to_string()
    }

    #[test]
    fn newest_account_reading_wins_across_sessions_and_incomplete_lines_wait() {
        let folder = std::env::temp_dir().join(format!("kairos-codex-{}", std::process::id()));
        fs::create_dir_all(folder.join("2026/12/29")).unwrap();
        let session = folder.join("2026/12/29/a.jsonl");
        let mut file = File::create(&session).unwrap();
        writeln!(file, "broken\n{}", event(40, 23.6)).unwrap();
        write!(file, "{}", event(70, 55.0)).unwrap();
        fs::write(folder.join("b.jsonl"), format!("{}\n", event(30, 10.0))).unwrap();
        let mut reader = Reader::default();
        let mut current = |seconds| reader.refresh(&folder, Timestamp::from_second(seconds).unwrap());

        let limits = current(80).unwrap();
        assert_eq!(limits.five_hour.unwrap().used_percentage, 24);
        assert_eq!(limits.seven_day.unwrap().used_percentage, 70);
        writeln!(file).unwrap();
        assert_eq!(current(90).unwrap().five_hour.unwrap().used_percentage, 55);
        assert_eq!(current(500).unwrap().five_hour, None);
        assert_eq!(current(1000), None);

        drop(file);
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn unrelated_events_and_other_quotas_do_not_replace_codex_usage() {
        let mut reader = Reader::default();
        reader.record(event(40, 23.0).as_bytes());
        reader.record(event(50, 92.0).replace("codex", "review").as_bytes());
        reader.record(event(60, 94.0).replace("token_count", "message").as_bytes());
        reader.record(event(70, 97.0).replace("300", "60").as_bytes());
        assert_eq!(reader.five_hour.unwrap().1.used_percentage, 23);
    }
}
