use std::io::{BufRead, Write};
use std::path::{Path, PathBuf};
use std::{env, fs, process};

use anyhow::{Context, Result, ensure};
use jiff::Timestamp;
use serde_json::{Map, Value, json};

use crate::claude;
use crate::language::tr;

const EVENTS: [&str; 8] = [
    "UserPromptSubmit",
    "PostToolUse",
    "PostToolUseFailure",
    "PermissionRequest",
    "Stop",
    "StopFailure",
    "Interrupt",
    "SessionEnd",
];

/// Claude Code's own settings file, edited without touching anything kairos did not add.
struct SettingsFile {
    path: PathBuf,
    /// `None` while the file does not exist.
    contents: Option<String>,
    settings: Map<String, Value>,
}

#[derive(Debug, PartialEq)]
enum StatusLine {
    Added,
    AlreadyRecords,
    /// Someone else's, which only its owner can extend safely.
    Foreign,
}

/// Adds the hooks and, when there is no status line yet, one that records the limits.
pub fn install(is_confirmed: bool, input: &mut impl BufRead, output: &mut impl Write) -> Result<()> {
    let mut file = SettingsFile::open()?;
    let executable = env::current_exe()?;
    let executable = executable
        .to_str()
        .with_context(|| tr!("kairos's location is not UTF-8", "lokasi kairos bukan UTF-8"))?;

    let added = add_hooks(&mut file.settings, executable)?;
    let status_line = add_status_line(&mut file.settings, executable);

    if added.is_empty() && status_line != StatusLine::Added {
        writeln!(
            output,
            "{}",
            tr!(
                "The kairos hooks are already there, nothing was changed.",
                "Hook kairos sudah terpasang, tidak ada yang diubah."
            )
        )?;
    } else {
        writeln!(
            output,
            "{}",
            tr!("This will be added to {}:", "Yang akan ditambah ke {}:"; file.path.display())
        )?;
        if !added.is_empty() {
            writeln!(
                output,
                "{}",
                tr!("\nHooks for {}:", "\nHook untuk {}:"; added.join(", "))
            )?;
            writeln!(output, "  {}", hook(executable))?;
        }
        if status_line == StatusLine::Added {
            writeln!(
                output,
                "{}",
                tr!(
                    "\nstatusLine, to record Claude's limits without showing anything:",
                    "\nstatusLine, untuk mencatat limit Claude tanpa menampilkan apa pun:"
                )
            )?;
            writeln!(output, "  {}", file.settings["statusLine"])?;
        }
        writeln!(
            output,
            "{}",
            tr!(
                "\nYour other settings stay as they are.",
                "\nPengaturan lain tidak diubah."
            )
        )?;

        if !is_confirmed && !confirm(input, output)? {
            writeln!(
                output,
                "{}",
                tr!("Cancelled, nothing was changed.", "Dibatalkan, tidak ada yang diubah.")
            )?;
            return Ok(());
        }
        file.save(output)?;
        writeln!(
            output,
            "{}",
            tr!(
                "Installed. If Claude Code does not notice, restart it.",
                "Terpasang. Kalau belum terbaca, buka ulang Claude Code."
            )
        )?;
    }

    if status_line == StatusLine::Foreign {
        writeln!(
            output,
            "\n{}\n  input=$(cat); printf '%s' \"$input\" | {};",
            tr!(
                "You already have a statusLine, so it was not changed. To record Claude's limits, add this to the start of its command, and read the data from $input:",
                "Kamu sudah punya statusLine, jadi tidak diubah. Untuk mencatat limit Claude, tambahkan ini di awal command-nya, dan baca datanya dari $input:"
            ),
            record_command(executable)
        )?;
    }

    Ok(())
}

/// Removes what `install` added, wherever kairos was installed at the time.
pub fn uninstall(is_confirmed: bool, input: &mut impl BufRead, output: &mut impl Write) -> Result<()> {
    let mut file = SettingsFile::open()?;
    let removed = remove_hooks(&mut file.settings)?;
    let removes_status_line = status_line_command(&file.settings).is_some_and(only_records);

    if removes_status_line {
        file.settings.shift_remove("statusLine");
    }

    if removed.is_empty() && !removes_status_line {
        writeln!(
            output,
            "{}",
            tr!(
                "There are no kairos hooks, nothing was changed.",
                "Hook kairos tidak terpasang, tidak ada yang diubah."
            )
        )?;
    } else {
        writeln!(
            output,
            "{}",
            tr!("This will be removed from {}:", "Yang akan dihapus dari {}:"; file.path.display())
        )?;
        if !removed.is_empty() {
            writeln!(
                output,
                "{}",
                tr!("  The kairos hooks for {}", "  Hook kairos untuk {}"; removed.join(", "))
            )?;
        }
        if removes_status_line {
            writeln!(
                output,
                "{}",
                tr!(
                    "  The statusLine that records Claude's limits",
                    "  statusLine yang mencatat limit Claude"
                )
            )?;
        }

        if !is_confirmed && !confirm(input, output)? {
            writeln!(
                output,
                "{}",
                tr!("Cancelled, nothing was changed.", "Dibatalkan, tidak ada yang diubah.")
            )?;
            return Ok(());
        }
        file.save(output)?;
        writeln!(output, "{}", tr!("Removed.", "Sudah dihapus."))?;
    }

    if status_line_command(&file.settings).is_some_and(records) {
        writeln!(
            output,
            "{}",
            tr!(
                "\nYour statusLine still runs `kairos limits record`. Remove that part yourself if you like.",
                "\nstatusLine kamu masih menjalankan `kairos limits record`. Hapus sendiri bagian itu kalau mau."
            )
        )?;
    }

    Ok(())
}

impl SettingsFile {
    fn open() -> Result<Self> {
        let path = claude::home()?.join("settings.json");
        // Dotfiles are often symlinked, and replacing the link would detach them...
        let path = fs::canonicalize(&path).unwrap_or(path);
        let contents = read(&path)?;
        let settings = match contents.as_deref().map(str::trim) {
            None | Some("") => Map::new(),
            Some(json) => serde_json::from_str(json)
                .with_context(|| tr!("{} is not valid JSON, so it was not changed", "{} bukan JSON yang valid, jadi tidak diubah"; path.display()))?,
        };

        Ok(Self {
            path,
            contents,
            settings,
        })
    }

    fn save(&self, output: &mut impl Write) -> Result<()> {
        ensure!(
            read(&self.path)? == self.contents,
            tr!("{} has just changed, please run this again", "{} baru saja berubah, coba jalankan lagi"; self.path.display())
        );
        fs::create_dir_all(self.path.parent().with_context(|| {
            tr!(
                "Claude Code's folder was not found",
                "folder Claude Code tidak ditemukan"
            )
        })?)?;

        let draft = self.path.with_extension(format!("json.{}", process::id()));
        if self.contents.is_some() {
            let backup = self
                .path
                .with_extension(format!("json.kairos-{}.bak", Timestamp::now().as_millisecond()));
            fs::copy(&self.path, &backup)
                .with_context(|| tr!("could not create a backup", "tidak bisa membuat cadangan"))?;
            writeln!(output, "{}", tr!("Backup: {}", "Cadangan: {}"; backup.display()))?;

            // Copying first keeps the file's permissions...
            fs::copy(&self.path, &draft)?;
        }

        fs::write(&draft, serde_json::to_string_pretty(&self.settings)? + "\n")
            .and_then(|()| fs::rename(&draft, &self.path))
            .with_context(|| tr!("could not write {}", "tidak bisa menulis {}"; self.path.display()))
    }
}

fn read(path: &Path) -> Result<Option<String>> {
    if !path.exists() {
        return Ok(None);
    }

    fs::read_to_string(path)
        .map(Some)
        .with_context(|| tr!("could not read {}", "tidak bisa membaca {}"; path.display()))
}

fn confirm(input: &mut impl BufRead, output: &mut impl Write) -> Result<bool> {
    write!(output, "{}", tr!("Continue? [y/N]: ", "Lanjut? [y/N]: "))?;
    output.flush()?;

    let mut answer = String::new();
    input.read_line(&mut answer)?;

    Ok(["y", "ya", "yes"].contains(&answer.trim().to_lowercase().as_str()))
}

/// Returns the events that had no kairos hook yet.
fn add_hooks(settings: &mut Map<String, Value>, executable: &str) -> Result<Vec<&'static str>> {
    let hooks = settings
        .entry("hooks")
        .or_insert_with(|| json!({}))
        .as_object_mut()
        .with_context(|| {
            tr!(
                "`hooks` in settings.json is not an object, so nothing was changed",
                "`hooks` di settings.json bukan objek, jadi tidak diubah"
            )
        })?;
    let mut added = Vec::new();

    for event in EVENTS {
        let groups = hooks
            .entry(event)
            .or_insert_with(|| json!([]))
            .as_array_mut()
            .with_context(|| {
                tr!(
                    "`hooks.{event}` in settings.json is not a list, so nothing was changed",
                    "`hooks.{event}` di settings.json bukan daftar, jadi tidak diubah"
                )
            })?;
        let is_installed = groups
            .iter()
            .filter_map(|group| group["hooks"].as_array())
            .flatten()
            .any(is_kairos_hook);

        if !is_installed {
            groups.push(json!({ "hooks": [hook(executable)] }));
            added.push(event);
        }
    }

    Ok(added)
}

/// Returns the events that had a kairos hook, and drops only what becomes empty by removing it.
fn remove_hooks(settings: &mut Map<String, Value>) -> Result<Vec<String>> {
    let Some(hooks) = settings.get_mut("hooks") else {
        return Ok(Vec::new());
    };
    let hooks = hooks.as_object_mut().with_context(|| {
        tr!(
            "`hooks` in settings.json is not an object, so nothing was changed",
            "`hooks` di settings.json bukan objek, jadi tidak diubah"
        )
    })?;
    let mut removed = Vec::new();

    hooks.retain(|event, groups| {
        let Some(groups) = groups.as_array_mut() else {
            return true;
        };
        let mut is_changed = false;

        groups.retain_mut(|group| {
            let Some(handlers) = group.get_mut("hooks").and_then(Value::as_array_mut) else {
                return true;
            };
            let before = handlers.len();
            handlers.retain(|handler| !is_kairos_hook(handler));
            is_changed |= handlers.len() < before;

            handlers.len() == before || !handlers.is_empty()
        });

        if is_changed {
            removed.push(event.clone());
        }
        !is_changed || !groups.is_empty()
    });

    if !removed.is_empty() && hooks.is_empty() {
        settings.shift_remove("hooks");
    }

    Ok(removed)
}

fn add_status_line(settings: &mut Map<String, Value>, executable: &str) -> StatusLine {
    if status_line_command(settings).is_some_and(records) {
        return StatusLine::AlreadyRecords;
    }
    if settings.get("statusLine").is_some_and(|line| !line.is_null()) {
        return StatusLine::Foreign;
    }

    settings.insert(
        "statusLine".into(),
        json!({ "type": "command", "command": record_command(executable) }),
    );
    StatusLine::Added
}

fn status_line_command(settings: &Map<String, Value>) -> Option<&str> {
    settings.get("statusLine")?.get("command")?.as_str()
}

fn records(command: &str) -> bool {
    command.contains("kairos") && command.contains("limits record")
}

/// Whether the status line is exactly the one `install` adds.
fn only_records(command: &str) -> bool {
    command
        .strip_suffix(" limits record")
        .is_some_and(|program| is_kairos(program.trim_matches('\'')) && !program.contains([';', '|', '&']))
}

fn hook(executable: &str) -> Value {
    json!({ "type": "command", "command": executable, "args": ["hook"], "timeout": 5 })
}

/// Also recognises hooks written by hand as one shell command.
fn is_kairos_hook(handler: &Value) -> bool {
    let Some(command) = handler["command"].as_str() else {
        return false;
    };

    match handler["args"].as_array() {
        Some(arguments) => is_kairos(command) && *arguments == ["hook"],
        None => command
            .trim()
            .strip_suffix(" hook")
            .is_some_and(|program| is_kairos(program.trim_matches(['\'', '"']))),
    }
}

fn is_kairos(program: &str) -> bool {
    matches!(program.rsplit(['/', '\\']).next(), Some("kairos" | "kairos.exe"))
}

fn record_command(executable: &str) -> String {
    let is_plain = executable
        .chars()
        .all(|character| character.is_ascii_alphanumeric() || "/._-".contains(character));

    if is_plain {
        format!("{executable} limits record")
    } else {
        format!("'{}' limits record", executable.replace('\'', r"'\''"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const KAIROS: &str = "/home/budi/.cargo/bin/kairos";

    fn settings(json: Value) -> Map<String, Value> {
        serde_json::from_value(json).unwrap()
    }

    #[test]
    fn installing_twice_adds_nothing_the_second_time() {
        let mut settings = Map::new();

        assert_eq!(add_hooks(&mut settings, KAIROS).unwrap(), EVENTS);
        assert_eq!(add_status_line(&mut settings, KAIROS), StatusLine::Added);
        let once = settings.clone();

        assert!(add_hooks(&mut settings, "/elsewhere/kairos").unwrap().is_empty());
        assert_eq!(add_status_line(&mut settings, KAIROS), StatusLine::AlreadyRecords);
        assert_eq!(settings, once);
    }

    #[test]
    fn removing_restores_the_hooks_of_others() {
        let original = settings(json!({
            "hooks": {
                "Stop": [{ "hooks": [{ "type": "command", "command": "notify-send done" }] }],
                "PreToolUse": [{ "matcher": "Bash", "hooks": [] }],
            },
            "theme": "dark",
        }));
        let mut settings = original.clone();

        add_hooks(&mut settings, KAIROS).unwrap();
        assert_eq!(settings["hooks"]["Stop"].as_array().unwrap().len(), 2);

        assert_eq!(remove_hooks(&mut settings).unwrap().len(), EVENTS.len());
        assert_eq!(settings, original);
    }

    #[test]
    fn hooks_written_by_hand_are_recognised() {
        for command in ["kairos hook", "~/.cargo/bin/kairos hook", "'/my apps/kairos' hook"] {
            assert!(is_kairos_hook(&json!({ "type": "command", "command": command })));
        }
        for command in ["notkairos hook", "kairos status", "echo hook"] {
            assert!(!is_kairos_hook(&json!({ "type": "command", "command": command })));
        }
    }

    #[test]
    fn the_status_line_of_others_is_kept() {
        let mut settings = settings(json!({ "statusLine": { "type": "command", "command": "my-status" } }));
        let original = settings.clone();

        assert_eq!(add_status_line(&mut settings, KAIROS), StatusLine::Foreign);
        assert_eq!(settings, original);
        assert!(!only_records("input=$(cat); echo \"$input\" | kairos limits record"));
        assert!(only_records(&record_command("/my apps/kairos")));
    }

    #[test]
    fn unexpected_hooks_are_refused() {
        for hooks in [json!([]), json!({ "Stop": "kairos hook" })] {
            assert!(add_hooks(&mut settings(json!({ "hooks": hooks })), KAIROS).is_err());
        }
    }
}
