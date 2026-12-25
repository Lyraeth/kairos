use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::{env, fs, io};

use anyhow::{Context, Result, bail, ensure};

use crate::language::tr;
use crate::prompt::confirm;
use crate::service;

const BRANCH: &str = "main";
const BUILT_IN: &str = env!("CARGO_MANIFEST_DIR");
const BUILT_FROM: &str = env!("KAIROS_COMMIT");

/// The clone kairos was built from.
struct Repository {
    folder: PathBuf,
}

/// Pulls the newest version, then builds and installs whatever is not current yet.
pub fn run(folder: Option<PathBuf>, is_confirmed: bool) -> Result<()> {
    ensure!(
        !cfg!(windows),
        tr!(
            "update does not work on Windows yet, install the newest version by hand",
            "update belum bisa di Windows, pasang versi terbaru secara manual"
        )
    );
    let repository = Repository::open(folder)?;
    repository.ensure_untouched()?;

    println!("{}", tr!("Looking for updates...", "Mencari versi baru..."));
    repository.run("git", &["fetch", "--quiet"])?;
    let news = repository.git(&["log", "--format=  %h %s", "HEAD..@{upstream}"])?;

    if news.is_empty() && repository.is_installed()? {
        println!("{}", tr!("Kairos is up to date.", "Kairos sudah versi terbaru."));
        return Ok(());
    }

    if news.is_empty() {
        println!(
            "{}",
            tr!(
                "The code is up to date, but not all of it is installed yet.",
                "Kodenya sudah terbaru, tapi belum semuanya terpasang."
            )
        );
    } else {
        println!("{}\n{news}", tr!("New:", "Yang baru:"));
    }
    if !is_confirmed && !confirm(&mut io::stdin().lock(), &mut io::stdout())? {
        println!(
            "{}",
            tr!("Cancelled, nothing was changed.", "Dibatalkan, tidak ada yang diubah.")
        );
        return Ok(());
    }

    if !news.is_empty() {
        repository.run("git", &["merge", "--ff-only", "--quiet", "@{upstream}"])?;
    }
    // The agent comes last, so an update that stopped halfway is noticed the next time...
    if server_folder()?.join(".env").exists() {
        repository.run("npm", &["ci"])?;
        repository.run("deploy/install.sh", &[])?;
    }
    repository.run("cargo", &["install", "--locked", "--path", "agent"])?;
    service::restart_if_running()?;

    println!("{}", tr!("Kairos is updated.", "Kairos sudah diperbarui."));
    Ok(())
}

impl Repository {
    fn open(folder: Option<PathBuf>) -> Result<Self> {
        let folder = match folder {
            Some(folder) => fs::canonicalize(&folder).unwrap_or(folder),
            None => Path::new(BUILT_IN).parent().map(Into::into).unwrap_or_default(),
        };
        ensure!(
            folder.join(".git").exists() && folder.join("agent/Cargo.toml").exists(),
            tr!(
                "there is no kairos repository in {}. If you moved it, run `kairos update --folder <new folder>`",
                "tidak ada repo kairos di {}. Kalau sudah dipindah, jalankan `kairos update --folder <folder baru>`";
                folder.display()
            )
        );

        Ok(Self { folder })
    }

    fn ensure_untouched(&self) -> Result<()> {
        let branch = self.git(&["branch", "--show-current"])?;
        ensure!(
            branch == BRANCH,
            tr!(
                "{} is not on the {BRANCH} branch, so nothing was changed",
                "{} tidak sedang di branch {BRANCH}, jadi tidak ada yang diubah";
                self.folder.display()
            )
        );
        ensure!(
            self.git(&["status", "--porcelain", "--untracked-files=no"])?.is_empty(),
            tr!(
                "{} has changes that are not committed, so nothing was changed",
                "{} punya perubahan yang belum di-commit, jadi tidak ada yang diubah";
                self.folder.display()
            )
        );

        Ok(())
    }

    /// Whether both the agent and, when there is one, the server were built from the current commit.
    fn is_installed(&self) -> Result<bool> {
        let head = self.git(&["rev-parse", "HEAD"])?;
        let server = server_folder()?;
        let is_server_current = !server.join(".env").exists()
            || fs::read_to_string(server.join("commit")).is_ok_and(|commit| commit.trim() == head);

        Ok(BUILT_FROM == head && is_server_current)
    }

    fn git(&self, arguments: &[&str]) -> Result<String> {
        let output = self
            .command("git", arguments)
            .output()
            .with_context(|| tr!("could not run git", "tidak bisa menjalankan git"))?;
        ensure!(
            output.status.success(),
            tr!("git failed: {}", "git gagal: {}"; String::from_utf8_lossy(&output.stderr).trim())
        );

        Ok(String::from_utf8_lossy(&output.stdout).trim_end().into())
    }

    /// Runs one step of the update, showing what it prints.
    fn run(&self, program: &str, arguments: &[&str]) -> Result<()> {
        let step = [&[program], arguments].concat().join(" ");
        println!("> {step}");

        let status = self
            .command(program, arguments)
            .status()
            .with_context(|| tr!("could not run `{step}`", "tidak bisa menjalankan `{step}`"))?;
        if !status.success() {
            bail!(tr!(
                "`{step}` failed, so the update stopped there. Run `kairos update` again once it is fixed",
                "`{step}` gagal, jadi update berhenti di situ. Jalankan `kairos update` lagi kalau sudah beres"
            ));
        }

        Ok(())
    }

    fn command(&self, program: &str, arguments: &[&str]) -> Command {
        // A script's relative path would be looked up from the folder kairos was started in...
        let program = if program.contains('/') {
            self.folder.join(program)
        } else {
            program.into()
        };
        let mut command = Command::new(program);
        command.args(arguments).current_dir(&self.folder).stdin(Stdio::null());

        command
    }
}

/// Where `deploy/install.sh` puts the server.
fn server_folder() -> Result<PathBuf> {
    let home = env::home_dir().with_context(|| tr!("the home folder was not found", "folder home tidak ditemukan"))?;

    Ok(home.join(".local/share/kairos-server"))
}
