use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

use serde_json::Value;

const ORIGINAL: &str = r#"{
  "zebra": 1,
  "theme": "dark",
  "hooks": {
    "Stop": [
      {
        "hooks": [
          {
            "type": "command",
            "command": "notify-send selesai"
          }
        ]
      }
    ]
  }
}
"#;

fn claude(home: &Path, arguments: &[&str], answer: &str) -> Output {
    kairos(home, "claude", arguments, answer)
}

fn kairos(home: &Path, tool: &str, arguments: &[&str], answer: &str) -> Output {
    let mut kairos = Command::new(env!("CARGO_BIN_EXE_kairos"))
        .arg(tool)
        .args(arguments)
        .env("CLAUDE_CONFIG_DIR", home)
        .env("CODEX_HOME", home)
        .env("XDG_CONFIG_HOME", home)
        .env("APPDATA", home)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();

    // Without a question kairos may exit before reading the answer...
    let _ = kairos.stdin.take().unwrap().write_all(answer.as_bytes());
    kairos.wait_with_output().unwrap()
}

fn home_with(name: &str, settings: Option<&str>) -> PathBuf {
    let home = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = fs::remove_dir_all(&home);
    fs::create_dir_all(&home).unwrap();
    if let Some(settings) = settings {
        fs::write(home.join("settings.json"), settings).unwrap();
    }

    home
}

fn settings(home: &Path) -> String {
    fs::read_to_string(home.join("settings.json")).unwrap()
}

fn backups(home: &Path) -> Vec<PathBuf> {
    fs::read_dir(home)
        .unwrap()
        .map(|file| file.unwrap().path())
        .filter(|path| path.extension().is_some_and(|extension| extension == "bak"))
        .collect()
}

#[test]
fn preview_lists_every_session_in_activity_order_until_it_ends() {
    let home = home_with("simultaneous-sessions", None);
    let record = |tool, id: &str, event: &str| {
        let input = serde_json::json!({ "session_id": id, "hook_event_name": event, "cwd": "/work/private" });
        assert!(kairos(&home, "hook", &[tool], &input.to_string()).status.success());
    };
    let preview = || {
        let output = kairos(&home, "preview", &["--room"], "");
        assert!(output.status.success());
        let report: Value = serde_json::from_slice(&output.stdout).unwrap();
        assert!(!report.to_string().contains("/work/private"));
        assert!(!report.to_string().contains("session-"));
        report["assistants"].clone()
    };

    record("claude", "session-a", "Stop");
    record("claude", "session-b", "PostToolUse");
    record("codex", "session-c", "PermissionRequest");
    fs::write(home.join("kairos/config.toml"), "away_after_minutes = 5").unwrap();

    let sessions = preview();
    assert_eq!(sessions.as_array().unwrap().len(), 3);
    assert_eq!(sessions[0]["activity"], "working");
    assert_eq!(sessions[1]["tool"], "codex");
    assert_eq!(sessions[1]["activity"], "permission");
    assert_eq!(sessions[2]["activity"], "idle");

    record("claude", "session-b", "SessionEnd");
    record("codex", "session-c", "PostToolUse");
    let sessions = preview();
    assert_eq!(sessions.as_array().unwrap().len(), 2);
    assert_eq!(sessions[0]["tool"], "codex");
    assert_eq!(sessions[0]["activity"], "working");
}

#[test]
fn nothing_changes_without_a_yes() {
    let home = home_with("claude-no", Some(ORIGINAL));

    for answer in ["", "\n", "n\n"] {
        let output = claude(&home, &["install"], answer);

        assert!(output.status.success());
        assert!(String::from_utf8_lossy(&output.stdout).contains("UserPromptSubmit"));
    }
    assert_eq!(settings(&home), ORIGINAL);
    assert!(backups(&home).is_empty());
}

#[test]
fn installing_backs_up_and_uninstalling_restores_the_file() {
    let home = home_with("claude-restore", Some(ORIGINAL));

    assert!(claude(&home, &["install"], "y\n").status.success());
    let installed = settings(&home);
    assert!(installed.starts_with("{\n  \"zebra\": 1,\n  \"theme\""));
    assert!(installed.contains("notify-send selesai"));
    let [backup] = &backups(&home)[..] else {
        panic!("expected one backup")
    };
    assert_eq!(fs::read_to_string(backup).unwrap(), ORIGINAL);

    assert!(claude(&home, &["install", "--yes"], "").status.success());
    assert_eq!(settings(&home), installed);
    assert_eq!(backups(&home).len(), 1);

    assert!(claude(&home, &["uninstall", "--yes"], "").status.success());
    assert_eq!(settings(&home), ORIGINAL);
}

#[test]
fn installed_hooks_record_a_session() {
    let home = home_with("claude-new", None);
    assert!(claude(&home, &["install", "--yes"], "").status.success());

    let settings: Value = serde_json::from_str(&settings(&home)).unwrap();
    let hook = &settings["hooks"]["Stop"][0]["hooks"][0];
    let mut process = Command::new(hook["command"].as_str().unwrap())
        .args(
            hook["args"]
                .as_array()
                .unwrap()
                .iter()
                .map(|argument| argument.as_str().unwrap()),
        )
        .env("XDG_CONFIG_HOME", &home)
        .env("APPDATA", &home)
        .stdin(Stdio::piped())
        .spawn()
        .unwrap();
    let event = r#"{ "session_id": "abc", "hook_event_name": "Stop", "cwd": "/work" }"#;
    process.stdin.take().unwrap().write_all(event.as_bytes()).unwrap();
    process.wait().unwrap();

    assert!(home.join("kairos/claude-sessions/abc.json").exists());
}

#[cfg(unix)]
#[test]
fn installed_codex_hooks_record_a_session_of_codex() {
    let home = home_with("codex-new", None);
    let output = kairos(&home, "codex", &["install", "--yes"], "");
    assert!(String::from_utf8_lossy(&output.stdout).contains("/hooks"));

    let hooks: Value = serde_json::from_str(&fs::read_to_string(home.join("hooks.json")).unwrap()).unwrap();
    let mut process = Command::new("sh")
        .args(["-c", hooks["hooks"]["Stop"][0]["hooks"][0]["command"].as_str().unwrap()])
        .env("XDG_CONFIG_HOME", &home)
        .env("CLAUDE_PROJECT_DIR", "/elsewhere")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let event =
        r#"{ "session_id": "abc", "hook_event_name": "Stop", "cwd": "/work", "last_assistant_message": "secret" }"#;
    process.stdin.take().unwrap().write_all(event.as_bytes()).unwrap();
    // Codex adds what a hook prints to the conversation, or refuses it...
    assert!(process.wait_with_output().unwrap().stdout.is_empty());

    let session = fs::read_to_string(home.join("kairos/claude-sessions/abc.json")).unwrap();
    assert!(session.contains(r#""tool":"codex","project":"/work""#));
    assert!(!session.contains("secret"));

    assert!(kairos(&home, "codex", &["uninstall", "--yes"], "").status.success());
    assert_eq!(fs::read_to_string(home.join("hooks.json")).unwrap(), "{}\n");
}

#[test]
fn invalid_settings_are_left_alone() {
    let broken = "{ \"theme\": \"dark\", // comment\n}";
    let home = home_with("claude-broken", Some(broken));

    assert!(!claude(&home, &["install", "--yes"], "").status.success());
    assert_eq!(settings(&home), broken);
}

#[cfg(unix)]
#[test]
fn a_symlinked_settings_file_stays_linked() {
    let home = home_with("claude-link", None);
    fs::write(home.join("dotfile.json"), ORIGINAL).unwrap();
    std::os::unix::fs::symlink(home.join("dotfile.json"), home.join("settings.json")).unwrap();

    assert!(claude(&home, &["install", "--yes"], "").status.success());
    assert!(home.join("settings.json").is_symlink());
    assert!(
        fs::read_to_string(home.join("dotfile.json"))
            .unwrap()
            .contains("SessionEnd")
    );
}

#[test]
fn both_limits_are_private_by_default_and_never_sent_to_rooms() {
    let home = home_with("shared-limits", None);
    let config = home.join("kairos");
    fs::create_dir_all(&config).unwrap();
    fs::write(config.join("config.toml"), "away_after_minutes = 5").unwrap();
    let now = jiff::Timestamp::now();
    let reset = now.as_second() + 3600;
    let claude = serde_json::json!({"rate_limits":{"five_hour":{"used_percentage":25,"resets_at":reset}}});
    assert!(
        kairos(&home, "limits", &["record"], &claude.to_string())
            .status
            .success()
    );
    fs::create_dir_all(home.join("sessions")).unwrap();
    let event = serde_json::json!({
        "type":"event_msg", "timestamp":now, "payload":{"type":"token_count","info":"private",
            "rate_limits":{"primary":{"window_minutes":300,"used_percent":93,"resets_at":reset}}
        }
    });
    fs::write(home.join("sessions/secret.jsonl"), format!("{event}\n")).unwrap();
    let preview = |args: &[&str]| {
        let output = kairos(&home, "preview", args, "");
        assert!(output.status.success());
        let report: Value = serde_json::from_slice(&output.stdout).unwrap();
        assert!(!report.to_string().contains("secret"));
        assert!(!report.to_string().contains("private"));
        report
    };

    let hidden = |report: Value| {
        assert!(report["limits"].is_null());
        assert!(report["codex_limits"].is_null());
    };
    hidden(preview(&[]));
    fs::write(config.join("control.json"), r#"{"shows_limits":true}"#).unwrap();
    let page = preview(&[]);
    assert_eq!(page["limits"]["five_hour"]["used_percentage"], 25);
    assert_eq!(page["codex_limits"]["five_hour"]["used_percentage"], 93);
    hidden(preview(&["--room"]));
    fs::write(config.join("control.json"), r#"{"shows_limits":true,"paused":true}"#).unwrap();
    hidden(preview(&[]));
}
