use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use serde_json::Value;

fn init(home: &Path, answers: &str) {
    let mut kairos = Command::new(env!("CARGO_BIN_EXE_kairos"))
        .arg("init")
        .env("XDG_CONFIG_HOME", home)
        .env("APPDATA", home)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();

    kairos.stdin.take().unwrap().write_all(answers.as_bytes()).unwrap();
    kairos.wait().unwrap();
}

fn empty_home(name: &str) -> PathBuf {
    let home = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = fs::remove_dir_all(&home);
    fs::create_dir_all(home.join("kairos")).unwrap();

    home
}

fn profile(home: &Path) -> Value {
    let control = fs::read(home.join("kairos/control.json")).unwrap();

    serde_json::from_slice::<Value>(&control).unwrap()["profile"].clone()
}

#[test]
fn the_first_init_creates_a_config_and_profile() {
    let home = empty_home("first-init");

    init(&home, "Budi\nfox\n");

    assert!(home.join("kairos/config.toml").exists());
    assert_eq!(profile(&home), serde_json::json!({ "name": "Budi", "mascot": "fox" }));
}

#[test]
fn another_init_changes_only_the_profile() {
    let home = empty_home("another-init");
    let config = "server = \"http://127.0.0.1:1\"\ntoken = \"secret\"\naway_after_minutes = 9\n";
    fs::write(home.join("kairos/config.toml"), config).unwrap();
    fs::write(home.join("kairos/control.json"), r#"{ "paused": true }"#).unwrap();

    init(&home, "Budi\nduck\n");

    assert_eq!(fs::read_to_string(home.join("kairos/config.toml")).unwrap(), config);
    assert_eq!(profile(&home), serde_json::json!({ "name": "Budi", "mascot": "duck" }));
    let control = fs::read_to_string(home.join("kairos/control.json")).unwrap();
    assert!(control.contains("\"paused\": true"));
}
