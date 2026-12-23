use std::collections::HashMap;
use std::fs::{self, File};
use std::io::{BufRead, BufReader, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::time::SystemTime;
use std::{env, mem};

use anyhow::{Context, Result};
use jiff::civil::Date;
use jiff::tz::TimeZone;
use jiff::{Timestamp, ZonedDateTime};
use serde::{Deserialize, Serialize};

use crate::config;

/// Tokens Claude Code used today on this computer.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Tokens {
    pub written: u64,
    /// Everything read and written, mostly the conversation being read again from the cache.
    pub processed: u64,
}

#[derive(Debug, PartialEq, Serialize, Deserialize)]
struct Saved {
    date: Date,
    tokens: Tokens,
}

/// Adds up the usage in Claude Code's transcripts, reading only what is new since the last time.
pub struct TokenCounter {
    transcripts: PathBuf,
    date: Date,
    offsets: HashMap<PathBuf, u64>,
    /// By message and request, because transcripts repeat a message for each of its parts.
    messages: HashMap<(String, Option<String>), Tokens>,
    total: Option<Tokens>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Entry {
    timestamp: Timestamp,
    request_id: Option<String>,
    message: Message,
}

#[derive(Deserialize)]
struct Message {
    id: String,
    usage: Usage,
}

#[derive(Default, Deserialize)]
#[serde(default)]
struct Usage {
    input_tokens: u64,
    output_tokens: u64,
    cache_creation_input_tokens: u64,
    cache_read_input_tokens: u64,
}

/// Today's tokens, as last counted by the running agent.
pub fn today() -> Tokens {
    let saved: Option<Saved> = path()
        .ok()
        .and_then(|path| fs::read(path).ok())
        .and_then(|contents| serde_json::from_slice(&contents).ok());

    saved
        .filter(|saved| saved.date == ZonedDateTime::now().date())
        .map_or_else(Tokens::default, |saved| saved.tokens)
}

impl TokenCounter {
    pub fn new() -> Result<Self> {
        let claude = env::var_os("CLAUDE_CONFIG_DIR")
            .map(PathBuf::from)
            .or_else(|| Some(env::home_dir()?.join(".claude")))
            .context("folder Claude Code tidak ditemukan")?;

        Ok(Self::reading(claude.join("projects")))
    }

    /// Counts what is new, and saves the total when it changed.
    pub fn refresh(&mut self) -> Result<()> {
        let date = ZonedDateTime::now().date();
        let total = self.count(date);

        if self.total != Some(total) {
            let path = path()?;
            let draft = path.with_extension("tmp");
            config::write_private(&draft, &serde_json::to_vec(&Saved { date, tokens: total })?)?;
            fs::rename(draft, path)?;
            self.total = Some(total);
        }

        Ok(())
    }

    fn reading(transcripts: PathBuf) -> Self {
        Self {
            transcripts,
            date: Date::MIN,
            offsets: HashMap::new(),
            messages: HashMap::new(),
            total: None,
        }
    }

    fn count(&mut self, today: Date) -> Tokens {
        if self.date != today {
            *self = Self {
                date: today,
                ..Self::reading(mem::take(&mut self.transcripts))
            };
        }

        for (transcript, length) in transcripts_since(&self.transcripts, today) {
            // One unreadable transcript shouldn't hide the others...
            let _ = self.read(transcript, length);
        }

        self.messages.values().fold(Tokens::default(), |total, tokens| Tokens {
            written: total.written + tokens.written,
            processed: total.processed + tokens.processed,
        })
    }

    fn read(&mut self, transcript: PathBuf, length: u64) -> Result<()> {
        let mut offset = self.offsets.get(&transcript).copied().unwrap_or(0);
        if offset == length {
            return Ok(());
        }
        if offset > length {
            offset = 0;
        }

        let mut file = File::open(&transcript)?;
        file.seek(SeekFrom::Start(offset))?;
        let mut lines = BufReader::new(file);
        let mut line = Vec::new();

        // A line without its ending is still being written, so it waits for the next time...
        while lines.read_until(b'\n', &mut line)? > 0 && line.ends_with(b"\n") {
            offset += line.len() as u64;
            self.add(&line);
            line.clear();
        }
        self.offsets.insert(transcript, offset);

        Ok(())
    }

    fn add(&mut self, line: &[u8]) {
        let Ok(entry) = serde_json::from_slice::<Entry>(line) else {
            return;
        };

        if entry.timestamp.to_zoned_datetime(TimeZone::system()).date() == self.date {
            let key = (entry.message.id, entry.request_id);
            self.messages.insert(key, entry.message.usage.into());
        }
    }
}

impl From<Usage> for Tokens {
    fn from(usage: Usage) -> Self {
        Self {
            written: usage.output_tokens,
            processed: usage.input_tokens
                + usage.output_tokens
                + usage.cache_creation_input_tokens
                + usage.cache_read_input_tokens,
        }
    }
}

/// Transcripts changed since the day started, with their length. Subagents have theirs in subfolders.
fn transcripts_since(folder: &Path, day: Date) -> Vec<(PathBuf, u64)> {
    let start = day
        .to_zoned_datetime(TimeZone::system())
        .and_then(SystemTime::try_from)
        .unwrap_or(SystemTime::UNIX_EPOCH);
    let mut found = Vec::new();
    let mut folders = vec![folder.to_path_buf()];

    while let Some(folder) = folders.pop() {
        for entry in fs::read_dir(folder).into_iter().flatten().flatten() {
            let path = entry.path();
            let Ok(details) = entry.metadata() else {
                continue;
            };

            if details.is_dir() {
                folders.push(path);
            } else if details.is_file()
                && path.extension().is_some_and(|extension| extension == "jsonl")
                && details.modified().is_ok_and(|modified| modified >= start)
            {
                found.push((path, details.len()));
            }
        }
    }

    found
}

fn path() -> Result<PathBuf> {
    Ok(config::directory()?.join("claude-tokens.json"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    fn line(id: &str, timestamp: Timestamp, output: u64) -> String {
        let entry = serde_json::json!({
            "type": "assistant",
            "timestamp": timestamp,
            "requestId": "request",
            "message": { "id": id, "content": "secret", "usage": {
                "input_tokens": 1,
                "output_tokens": output,
                "cache_creation_input_tokens": 10,
                "cache_read_input_tokens": 100,
            } },
        });

        format!("{entry}\n")
    }

    fn append(transcript: &Path, text: &str) {
        let mut file = File::options().create(true).append(true).open(transcript).unwrap();
        file.write_all(text.as_bytes()).unwrap();
    }

    fn folder(name: &str) -> PathBuf {
        let folder = env::temp_dir().join(format!("kairos-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(folder.join("project/session/subagents")).unwrap();

        folder
    }

    #[test]
    fn each_message_of_today_counts_once() {
        let folder = folder("tokens-once");
        let now = Timestamp::now();
        let yesterday = now - jiff::SignedDuration::from_hours(48);
        let first = line("first", now, 5);
        append(&folder.join("project/a.jsonl"), &format!("{first}{first}not json\n"));
        append(&folder.join("project/a.jsonl"), &line("old", yesterday, 1000));
        // Resuming a session copies its messages...
        append(&folder.join("project/b.jsonl"), &first);
        append(
            &folder.join("project/session/subagents/c.jsonl"),
            &line("subagent", now, 7),
        );

        let total = TokenCounter::reading(folder.clone()).count(ZonedDateTime::now().date());
        fs::remove_dir_all(folder).unwrap();

        assert_eq!(
            total,
            Tokens {
                written: 12,
                processed: 234
            }
        );
    }

    #[test]
    fn new_lines_are_added_once_they_are_complete() {
        let folder = folder("tokens-append");
        let transcript = folder.join("project/a.jsonl");
        let today = ZonedDateTime::now().date();
        let mut counter = TokenCounter::reading(folder.clone());
        let second = line("second", Timestamp::now(), 7);
        let (start, end) = second.split_at(40);

        append(&transcript, &line("first", Timestamp::now(), 5));
        append(&transcript, start);
        assert_eq!(counter.count(today).written, 5);

        append(&transcript, end);
        assert_eq!(counter.count(today).written, 12);
        assert_eq!(counter.count(today).written, 12);

        fs::remove_dir_all(folder).unwrap();
    }
}
