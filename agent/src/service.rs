use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;
use std::{env, fs, thread};

use anyhow::{Context, Result, bail, ensure};

use crate::config;
use crate::language::tr;
use crate::status::RunningAgent;

const UNIT: &str = "kairos-agent.service";

/// Runs the agent in the background now and after every login.
pub fn start() -> Result<()> {
    if RunningAgent::exists()? {
        bail!(tr!(
            "the agent is already running. If it runs in another terminal, stop it there with Ctrl+C first",
            "agent sudah jalan. Kalau jalan di terminal lain, hentikan dulu dengan Ctrl+C"
        ));
    }

    let path = unit_path()?;
    fs::create_dir_all(
        path.parent()
            .with_context(|| tr!("systemd's folder was not found", "folder systemd tidak ditemukan"))?,
    )?;
    fs::write(&path, unit(&env::current_exe()?))?;
    systemctl(&["daemon-reload"])?;
    systemctl(&["enable", "--now", UNIT])?;

    for _ in 0..20 {
        if RunningAgent::exists()? {
            println!(
                "{}",
                tr!(
                    "The agent runs in the background, and starts at every login.",
                    "Agent jalan di latar belakang, dan otomatis jalan tiap kamu login."
                )
            );
            return Ok(());
        }
        thread::sleep(Duration::from_millis(100));
    }

    bail!(tr!(
        "the agent did not start, check `journalctl --user -u {UNIT}`",
        "agent tidak mau jalan, cek `journalctl --user -u {UNIT}`"
    ))
}

pub fn stop() -> Result<()> {
    if unit_path()?.exists() {
        systemctl(&["disable", "--now", UNIT])?;
    }

    ensure!(
        !RunningAgent::exists()?,
        tr!(
            "the agent still runs in another terminal, stop it there with Ctrl+C",
            "agent masih jalan di terminal lain, hentikan dengan Ctrl+C di sana"
        )
    );
    println!(
        "{}",
        tr!(
            "The agent stopped and no longer starts at login.",
            "Agent berhenti dan tidak lagi jalan otomatis."
        )
    );

    Ok(())
}

/// Lets the running agent continue as the version that was just installed.
pub fn restart_if_running() -> Result<()> {
    if systemctl(&["is-active", UNIT]).is_ok() {
        return systemctl(&["restart", UNIT]);
    }
    if RunningAgent::exists().unwrap_or(false) {
        println!(
            "{}",
            tr!(
                "The agent runs in another terminal. Restart it there to use the new version.",
                "Agent jalan di terminal lain. Jalankan ulang di sana untuk memakai versi baru."
            )
        );
    }

    Ok(())
}

fn unit(executable: &Path) -> String {
    let executable = executable
        .display()
        .to_string()
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('%', "%%");

    format!(
        "[Unit]
Description=Kairos presence agent
PartOf=graphical-session.target
After=graphical-session.target

[Service]
ExecStart=\"{executable}\" run
Restart=on-failure
RestartSec=5

[Install]
WantedBy=graphical-session.target
"
    )
}

fn unit_path() -> Result<PathBuf> {
    ensure!(
        cfg!(target_os = "linux"),
        tr!(
            "start and stop only work on Linux for now, use `kairos run`",
            "start dan stop baru didukung di Linux, pakai `kairos run`"
        )
    );
    let configs = config::directory()?;

    Ok(configs.with_file_name("systemd").join("user").join(UNIT))
}

fn systemctl(arguments: &[&str]) -> Result<()> {
    let output = Command::new("systemctl")
        .arg("--user")
        .args(arguments)
        .output()
        .with_context(|| tr!("could not run systemctl", "tidak bisa menjalankan systemctl"))?;

    ensure!(
        output.status.success(),
        tr!("systemctl failed: {}", "systemctl gagal: {}"; String::from_utf8_lossy(&output.stderr).trim())
    );

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unusual_paths_are_escaped_for_systemd() {
        let unit = unit(Path::new("/home/me/100% mine/kairos"));

        assert!(unit.contains("ExecStart=\"/home/me/100%% mine/kairos\" run\n"));
    }
}
