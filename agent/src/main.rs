mod claude;
mod config;
mod control;
mod report;
mod sensors;
mod service;
mod status;

use std::path::PathBuf;
use std::sync::mpsc::{self, RecvTimeoutError};
use std::time::{Duration, Instant};
use std::{env, fs};

use anyhow::{Context, Result};
use clap::{Parser, Subcommand, ValueEnum};

use crate::config::Config;
use crate::control::{Control, Note};
use crate::report::Report;
use crate::status::{Delivery, RunningAgent};

const CHECK_EVERY: Duration = Duration::from_secs(3);
const HEARTBEAT_EVERY: Duration = Duration::from_secs(30);

#[derive(Parser)]
#[command(name = "kairos", about = "Kirim status laptop ke halaman kairos")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Buat file konfigurasi dengan token acak
    Init,
    /// Jalankan agent di latar belakang, juga otomatis tiap login
    Start,
    /// Hentikan agent dan matikan jalan otomatis
    Stop,
    /// Jalankan agent di terminal ini
    Run,
    /// Tampil offline dan berhenti mengirim status
    Pause,
    /// Kirim status lagi
    Resume,
    /// Tampilkan atau sembunyikan musik
    Music { visibility: Visibility },
    /// Lihat kondisi agent dan pengaturan, atau pasang pesan status
    Status {
        message: Option<String>,
        /// Hapus pesan status
        #[arg(long, conflicts_with = "message")]
        clear: bool,
        /// Hapus otomatis setelah durasi ini, misalnya 30m atau 1h30m
        #[arg(long = "for", value_parser = control::parse_duration, requires = "message")]
        duration: Option<Duration>,
    },
    /// Atur project yang namanya boleh tampil
    Project {
        #[command(subcommand)]
        action: ProjectAction,
    },
    /// Terima kejadian dari hook Claude Code
    #[command(hide = true)]
    Hook,
    /// Tampilkan persis data yang dikirim saat ini
    Preview,
}

#[derive(Subcommand)]
enum ProjectAction {
    /// Izinkan sebuah folder, bawaannya folder ini
    Add {
        folder: Option<PathBuf>,
        /// Nama yang tampil, bawaannya nama folder
        #[arg(long)]
        name: Option<String>,
    },
    /// Jadikan privat lagi
    Remove { folder: Option<PathBuf> },
    /// Lihat project yang diizinkan
    List,
}

#[derive(Clone, Copy, PartialEq, ValueEnum)]
enum Visibility {
    On,
    Off,
}

fn main() -> Result<()> {
    match Cli::parse().command {
        Command::Init => {
            let path = Config::create()?;
            println!("Konfigurasi dibuat di {}", path.display());
            println!("Salin token di dalamnya ke KAIROS_TOKEN pada .env server.");
            Ok(())
        }
        Command::Start => {
            Config::load()?;
            service::start()
        }
        Command::Stop => service::stop(),
        Command::Run => run(&Config::load()?),
        Command::Pause => change(|control| control.paused = true),
        Command::Resume => change(|control| control.paused = false),
        Command::Music { visibility } => change(|control| control.music_hidden = visibility == Visibility::Off),
        Command::Status {
            message: None,
            clear: false,
            ..
        } => status::print(&Control::load()?, &Config::load()?),
        Command::Status { message, duration, .. } => {
            let note = message.map(|text| Note::new(&text, duration)).transpose()?;
            change(|control| control.note = note)
        }
        Command::Project { action } => project(action),
        Command::Hook => {
            // Claude Code must never notice a problem here...
            let _ = claude::record();
            Ok(())
        }
        Command::Preview => {
            let control = Control::load()?;
            let report = Report::collect(&control, &Config::load()?);
            println!("{}", serde_json::to_string_pretty(&report)?);
            remind_if_paused(&control);
            Ok(())
        }
    }
}

fn project(action: ProjectAction) -> Result<()> {
    let resolve = |folder: Option<PathBuf>| -> Result<PathBuf> {
        let folder = folder.map_or_else(env::current_dir, Ok)?;
        Ok(fs::canonicalize(&folder).unwrap_or(folder))
    };

    match action {
        ProjectAction::Add { folder, name } => {
            let mut control = Control::load()?;
            control.allow_project(resolve(folder)?, name)?;
            change(|saved| saved.projects = control.projects)
        }
        ProjectAction::Remove { folder } => {
            let folder = resolve(folder)?;
            change(|control| {
                control.projects.remove(&folder);
            })
        }
        ProjectAction::List => {
            for (folder, name) in Control::load()?.projects {
                println!("{name:<20}{}", folder.display());
            }
            Ok(())
        }
    }
}

fn run(config: &Config) -> Result<()> {
    let _running = RunningAgent::claim()?;
    let (stop, stopped) = mpsc::channel();
    ctrlc::set_handler(move || {
        let _ = stop.send(());
    })?;

    println!(
        "Agent jalan, mengirim ke {}. Tekan Ctrl+C untuk berhenti.",
        config.server
    );
    if let Ok(control) = Control::load() {
        remind_if_paused(&control);
    }

    let mut sent: Option<(Report, Instant)> = None;
    let mut failing = false;

    loop {
        // An unreadable control file may be hiding a pause, so share nothing...
        let report = Control::load().map_or_else(|_| Report::offline(), |control| Report::collect(&control, config));

        if is_due(&report, sent.as_ref()) {
            match report.send(config) {
                Ok(()) => {
                    if failing {
                        eprintln!("Terhubung lagi ke server.");
                    }
                    failing = false;
                    Delivery::record()?;
                    sent = Some((report, Instant::now()));
                }
                Err(error) => {
                    if !failing {
                        eprintln!("Gagal mengirim status, akan dicoba lagi: {error:#}");
                    }
                    failing = true;
                }
            }
        }

        match stopped.recv_timeout(CHECK_EVERY) {
            Err(RecvTimeoutError::Timeout) => {}
            _ => return Report::offline().send(config),
        }
    }
}

fn is_due(report: &Report, sent: Option<&(Report, Instant)>) -> bool {
    sent.is_none_or(|(last, at)| last != report || (!report.is_offline() && at.elapsed() >= HEARTBEAT_EVERY))
}

/// Saves the change, then sends it right away instead of waiting for the running agent.
fn change(apply: impl FnOnce(&mut Control)) -> Result<()> {
    let config = Config::load()?;
    let mut control = Control::load()?;
    apply(&mut control);
    control.save()?;

    Report::collect(&control, &config)
        .send(&config)
        .context("perubahan tersimpan, tapi server belum bisa dihubungi")?;
    println!("Tersimpan dan terkirim.");
    remind_if_paused(&control);

    Ok(())
}

fn remind_if_paused(control: &Control) {
    if control.paused {
        eprintln!("Sedang pause: halaman tampil offline. Jalankan `kairos resume` untuk aktif lagi.");
    }
}
