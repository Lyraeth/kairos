use std::path::PathBuf;
use std::process::Command;
use std::time::Duration;
use std::{env, io};

use anyhow::{Context, Result, ensure};

use crate::language::tr;
use crate::prompt::confirm;

const RELEASE: &str = "https://github.com/Lyraeth/kairos/releases/latest/download";
const BUILT_FROM: &str = env!("KAIROS_COMMIT");

/// Runs the installer of the newest release, unless this is that release.
pub fn run(folder: Option<PathBuf>, is_confirmed: bool) -> Result<()> {
    ensure!(
        folder.is_none(),
        tr!(
            "--folder is only for Linux, where kairos is built from its repository",
            "--folder cuma untuk Linux, karena di sana kairos di-build dari repo"
        )
    );
    // Tests put a release on this computer...
    let release = env::var("KAIROS_DOWNLOAD").unwrap_or_else(|_| RELEASE.into());

    println!("{}", tr!("Looking for updates...", "Mencari versi baru..."));
    if newest_commit(&release)? == BUILT_FROM {
        println!("{}", tr!("Kairos is up to date.", "Kairos sudah versi terbaru."));
        return Ok(());
    }

    println!("{}", tr!("There is a new version.", "Ada versi baru."));
    if !is_confirmed && !confirm(&mut io::stdin().lock(), &mut io::stdout())? {
        println!(
            "{}",
            tr!("Cancelled, nothing was changed.", "Dibatalkan, tidak ada yang diubah.")
        );
        return Ok(());
    }

    let status = Command::new("powershell.exe")
        .args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command"])
        .arg(format!(
            "$ErrorActionPreference = 'Stop'; irm '{release}/install.ps1' | iex"
        ))
        .status()
        .with_context(|| tr!("could not run PowerShell", "tidak bisa menjalankan PowerShell"))?;
    ensure!(status.success(), tr!("the update failed", "update gagal"));

    println!("{}", tr!("Kairos is updated.", "Kairos sudah diperbarui."));
    Ok(())
}

fn newest_commit(release: &str) -> Result<String> {
    let client: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(15)))
        .build()
        .into();
    let commit = client
        .get(format!("{release}/commit.txt"))
        .call()
        .and_then(|mut answer| answer.body_mut().read_to_string())
        .with_context(|| {
            tr!(
                "could not ask GitHub for the newest version",
                "tidak bisa mengecek versi terbaru di GitHub"
            )
        })?;

    Ok(commit.trim().into())
}
