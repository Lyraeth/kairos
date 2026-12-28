use std::fs;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpStream;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};

use serde_json::{Value, json};

/// The settings page of a home that no server listens to, stopped when dropped.
struct Web {
    process: Child,
    home: PathBuf,
    address: String,
    code: String,
}

impl Web {
    fn start(name: &str) -> Self {
        let home = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
        let _ = fs::remove_dir_all(&home);
        fs::create_dir_all(home.join("kairos")).unwrap();
        let config = "server = \"http://127.0.0.1:1\"\ntoken = \"secret\"\naway_after_minutes = 5\n";
        fs::write(home.join("kairos/config.toml"), config).unwrap();

        let mut process = Command::new(env!("CARGO_BIN_EXE_kairos"))
            .arg("web")
            .env("XDG_CONFIG_HOME", &home)
            .env("APPDATA", &home)
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let mut line = String::new();
        BufReader::new(process.stdout.as_mut().unwrap())
            .read_line(&mut line)
            .unwrap();
        let (address, code) = line.trim().split_once("http://").unwrap().1.split_once("/#").unwrap();

        Self {
            address: address.into(),
            code: code.into(),
            process,
            home,
        }
    }

    fn request(&self, method: &str, path: &str, host: &str, code: &str, body: &str) -> (u16, String) {
        let mut stream = TcpStream::connect(&self.address).unwrap();
        let length = body.len();
        write!(
            stream,
            "{method} {path} HTTP/1.1\r\nHost: {host}\r\nX-Kairos-Code: {code}\r\nContent-Length: {length}\r\nConnection: close\r\n\r\n{body}"
        )
        .unwrap();
        let mut response = String::new();
        stream.read_to_string(&mut response).unwrap();
        let (head, body) = response.split_once("\r\n\r\n").unwrap();

        (head.split(' ').nth(1).unwrap().parse().unwrap(), body.into())
    }

    fn change(&self, change: Value) -> (u16, Value) {
        let (status, body) = self.request("POST", "/settings", &self.address, &self.code, &change.to_string());

        (status, serde_json::from_str(&body).unwrap())
    }

    fn control(&self) -> Option<Value> {
        let contents = fs::read(self.home.join("kairos/control.json")).ok()?;

        serde_json::from_slice(&contents).ok()
    }
}

impl Drop for Web {
    fn drop(&mut self) {
        let _ = self.process.kill();
        let _ = self.process.wait();
    }
}

#[test]
fn settings_need_the_code_and_the_right_host() {
    let web = Web::start("web-access");
    let pause = r#"{ "change": "paused", "on": true }"#;

    for (host, code) in [
        (web.address.as_str(), ""),
        (web.address.as_str(), "wrong"),
        ("evil.example.com", web.code.as_str()),
    ] {
        assert_eq!(web.request("GET", "/settings", host, code, "").0, 403);
        assert_eq!(web.request("POST", "/settings", host, code, pause).0, 403);
    }
    assert_eq!(web.control(), None);

    let (status, page) = web.request("GET", "/", &web.address, "", "");
    assert_eq!(status, 200);
    assert!(!page.contains(&web.code));
}

#[test]
fn changes_are_saved_even_while_the_server_is_down() {
    let web = Web::start("web-changes");

    let (status, settings) = web.change(json!({ "change": "paused", "on": true }));
    assert_eq!(status, 200);
    assert_eq!(settings["paused"], true);
    assert!(settings["warning"].is_string());

    web.change(json!({ "change": "music", "on": false }));
    web.change(json!({ "change": "profile", "name": " Budi ", "mascot": "fox" }));
    let (_, settings) = web.change(json!({ "change": "note", "text": "lagi ngopi", "minutes": 30 }));
    assert_eq!(settings["note"], json!({ "text": "lagi ngopi", "minutes_left": 30 }));

    let control = web.control().unwrap();
    assert_eq!(control["paused"], true);
    assert_eq!(control["music_hidden"], true);
    assert_eq!(control["profile"], json!({ "name": "Budi", "mascot": "fox" }));

    let (_, settings) = web.change(json!({ "change": "seasons", "on": false }));
    assert_eq!(settings["seasons"], false);
    let (_, settings) = web.change(json!({ "change": "profile", "name": "Budi", "mascot": "cow" }));
    assert_eq!(settings["seasons"], false);
}

#[test]
fn projects_can_be_allowed_and_made_private_again() {
    let web = Web::start("web-projects");
    let folder = fs::canonicalize(&web.home).unwrap();
    // Windows adds a prefix that people and other programs leave out...
    let folder = folder.to_str().unwrap().trim_start_matches(r"\\?\");

    let (_, settings) = web.change(json!({ "change": "add_project", "folder": folder, "name": "" }));
    assert_eq!(
        settings["projects"],
        json!([{ "folder": folder, "name": "web-projects" }])
    );

    assert_eq!(settings["room_projects"], false);
    let (_, settings) = web.change(json!({ "change": "room_projects", "on": true }));
    assert_eq!(settings["room_projects"], true);

    let (_, settings) = web.change(json!({ "change": "remove_project", "folder": folder }));
    assert_eq!(settings["projects"], json!([]));
}

#[test]
fn invalid_changes_are_refused() {
    let web = Web::start("web-invalid");

    for change in [
        json!({ "change": "profile", "name": " ", "mascot": "cat" }),
        json!({ "change": "note", "text": "a".repeat(141), "minutes": null }),
        json!({ "change": "add_project", "folder": "/does/not/exist", "name": null }),
        json!({ "change": "add_project", "folder": "relative", "name": null }),
        json!({ "change": "token", "on": true }),
    ] {
        let (status, answer) = web.change(change);
        assert_eq!(status, 422);
        assert!(answer["error"].is_string());
    }
    assert_eq!(web.control(), None);
}

#[test]
fn the_language_changes_right_away() {
    let web = Web::start("web-language");
    let blank = json!({ "change": "hide_app", "name": " " });
    assert_eq!(web.change(blank.clone()).1["error"], "the app name is empty");

    let (_, settings) = web.change(json!({ "change": "language", "language": "id" }));

    assert_eq!(settings["language"], "id");
    assert_eq!(web.change(blank).1["error"], "nama aplikasi kosong");
    assert_eq!(web.control().unwrap()["language"], "id");
}
