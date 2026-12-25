use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn home(name: &str) -> PathBuf {
    let home = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = fs::remove_dir_all(&home);
    fs::create_dir_all(home.join("kairos")).unwrap();
    let config = "server = \"http://127.0.0.1:1\"\ntoken = \"secret\"\naway_after_minutes = 5\n";
    fs::write(home.join("kairos/config.toml"), config).unwrap();

    home
}

/// Everything the command prints, errors included.
fn kairos(home: &Path, arguments: &[&str]) -> String {
    let output = Command::new(env!("CARGO_BIN_EXE_kairos"))
        .args(arguments)
        .env("XDG_CONFIG_HOME", home)
        .env("APPDATA", home)
        .env("LANG", "id_ID.UTF-8")
        .output()
        .unwrap();

    String::from_utf8([output.stdout, output.stderr].concat()).unwrap()
}

#[test]
fn commands_are_in_english_until_another_language_is_chosen() {
    let home = home("language");

    assert!(kairos(&home, &["--help"]).contains("Show or hide music"));
    assert!(kairos(&home, &["name", " "]).contains("the name is empty"));

    assert!(kairos(&home, &["language", "id"]).contains("bahasa Indonesia"));
    assert!(kairos(&home, &["--help"]).contains("Tampilkan atau sembunyikan musik"));
    assert!(kairos(&home, &["project", "add", "--help"]).contains("bawaannya nama folder"));
    assert!(kairos(&home, &["name", " "]).contains("nama kosong"));
    assert!(kairos(&home, &["language"]).contains("* id"));

    kairos(&home, &["language", "en"]);
    assert!(kairos(&home, &["name", " "]).contains("the name is empty"));
}

#[cfg(unix)]
#[test]
fn a_reader_that_stops_early_is_not_an_error() {
    use std::process::Stdio;

    let mut kairos = Command::new("sh")
        .args(["-c", "sleep 0.1; exec \"$0\" mascot", env!("CARGO_BIN_EXE_kairos")])
        .env("XDG_CONFIG_HOME", home("closed-output"))
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    drop(kairos.stdout.take());

    let output = kairos.wait_with_output().unwrap();

    assert!(output.status.success());
    assert!(output.stderr.is_empty(), "{}", String::from_utf8_lossy(&output.stderr));
}
