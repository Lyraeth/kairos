#![cfg(unix)]

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;

/// A clone that is one commit behind, on a computer where every other program only logs its name.
struct Computer {
    root: PathBuf,
}

impl Computer {
    fn new(name: &str) -> Self {
        let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
        let _ = fs::remove_dir_all(&root);
        let computer = Self { root };

        fs::create_dir_all(computer.path("origin/agent")).unwrap();
        fs::create_dir_all(computer.path("origin/deploy")).unwrap();
        fs::write(computer.path("origin/agent/Cargo.toml"), "").unwrap();
        computer.script("origin/deploy/install.sh", "install.sh");
        for program in ["npm", "cargo", "systemctl"] {
            computer.script(&format!("bin/{program}"), program);
        }

        computer.git("origin", &["init", "--quiet", "--initial-branch=main"]);
        computer.git("origin", &["add", "."]);
        computer.git("origin", &["commit", "--quiet", "--message=First"]);
        computer.git(".", &["clone", "--quiet", "origin", "clone"]);
        computer.git(
            "origin",
            &["commit", "--quiet", "--allow-empty", "--message=Add a parrot"],
        );
        fs::create_dir_all(computer.path(".local/share/kairos-server")).unwrap();
        fs::write(computer.path(".local/share/kairos-server/.env"), "").unwrap();

        computer
    }

    fn path(&self, path: &str) -> PathBuf {
        self.root.join(path)
    }

    /// Writes a program that logs its name, then fails when a file called `<name>-fails` exists.
    fn script(&self, path: &str, name: &str) {
        let path = self.path(path);
        let root = self.root.display();
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(
            &path,
            format!("#!/bin/sh\necho \"{name} $*\" >> '{root}/log'\n[ ! -e '{root}/{name}-fails' ]\n"),
        )
        .unwrap();
        fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap();
    }

    fn git(&self, folder: &str, arguments: &[&str]) -> String {
        let output = Command::new("git")
            .args(["-c", "user.name=Test", "-c", "user.email=test@example.com"])
            .args(arguments)
            .current_dir(self.path(folder))
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .output()
            .unwrap();
        assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));

        String::from_utf8(output.stdout).unwrap()
    }

    fn update(&self, arguments: &[&str]) -> (bool, String) {
        let path = format!("{}:{}", self.path("bin").display(), std::env::var("PATH").unwrap());
        let output = Command::new(env!("CARGO_BIN_EXE_kairos"))
            .arg("update")
            .arg("--folder")
            .arg(self.path("clone"))
            .args(arguments)
            .current_dir(&self.root)
            .env("HOME", &self.root)
            .env("XDG_CONFIG_HOME", self.path(".config"))
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("PATH", path)
            .output()
            .unwrap();

        (
            output.status.success(),
            String::from_utf8([output.stdout, output.stderr].concat()).unwrap(),
        )
    }

    /// The steps that ran, without the checks on the agent's service.
    fn steps(&self) -> Vec<String> {
        fs::read_to_string(self.path("log"))
            .unwrap_or_default()
            .lines()
            .filter(|line| !line.starts_with("systemctl"))
            .map(|line| line.trim_end().into())
            .collect()
    }

    fn is_pulled(&self) -> bool {
        self.git("clone", &["rev-parse", "HEAD"]) == self.git("origin", &["rev-parse", "HEAD"])
    }
}

const STEPS: [&str; 3] = ["npm ci", "install.sh", "cargo install --locked --path agent"];

#[test]
fn the_newest_version_is_pulled_and_installed() {
    let computer = Computer::new("update");

    let (succeeded, output) = computer.update(&["--yes"]);

    assert!(succeeded, "{output}");
    assert!(output.contains("Add a parrot"));
    assert!(computer.is_pulled());
    assert_eq!(computer.steps(), STEPS);
    let log = fs::read_to_string(computer.path("log")).unwrap();
    assert!(log.contains("systemctl --user restart kairos-agent.service"));
}

#[test]
fn nothing_changes_without_a_yes() {
    let computer = Computer::new("update-no");

    let (succeeded, output) = computer.update(&[]);

    assert!(succeeded && output.contains("Add a parrot"));
    assert!(!computer.is_pulled());
    assert!(computer.steps().is_empty());
}

#[test]
fn a_failed_step_stops_the_update_and_can_be_tried_again() {
    let computer = Computer::new("update-failure");
    fs::write(computer.path("install.sh-fails"), "").unwrap();

    let (succeeded, output) = computer.update(&["--yes"]);
    assert!(!succeeded && output.contains("`deploy/install.sh` failed"));
    assert_eq!(computer.steps(), STEPS[..2]);

    fs::remove_file(computer.path("install.sh-fails")).unwrap();
    assert!(computer.update(&["--yes"]).0);
    assert_eq!(computer.steps()[2..], STEPS);
}

#[test]
fn work_in_progress_is_left_alone() {
    let computer = Computer::new("update-dirty");

    fs::write(computer.path("clone/agent/Cargo.toml"), "changed").unwrap();
    assert!(!computer.update(&["--yes"]).0);

    computer.git("clone", &["checkout", "--quiet", "--", "."]);
    computer.git("clone", &["checkout", "--quiet", "-b", "idea"]);
    assert!(!computer.update(&["--yes"]).0);
    assert!(computer.steps().is_empty());
}

#[test]
fn an_agent_that_is_stopped_stays_stopped_and_no_server_is_added() {
    let computer = Computer::new("update-agent-only");
    fs::remove_file(computer.path(".local/share/kairos-server/.env")).unwrap();
    fs::write(computer.path("systemctl-fails"), "").unwrap();

    assert!(computer.update(&["--yes"]).0);

    assert_eq!(computer.steps(), STEPS[2..]);
    assert!(!fs::read_to_string(computer.path("log")).unwrap().contains("restart"));
}
