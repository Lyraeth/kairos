mod claude;
mod claude_settings;
mod config;
mod control;
mod editor;
mod limits;
mod profile;
mod report;
mod sensors;
mod service;
mod status;
mod today;
mod tokens;
mod web;

use std::path::PathBuf;
use std::sync::mpsc::{self, RecvTimeoutError};
use std::time::{Duration, Instant};
use std::{env, fs, io, thread};

use anyhow::{Context, Result, ensure};
use clap::{Parser, Subcommand, ValueEnum};

use crate::config::Config;
use crate::control::{Control, Note};
use crate::profile::{Mascot, Profile};
use crate::report::Report;
use crate::status::{Delivery, RunningAgent};
use crate::today::OnlineToday;
use crate::tokens::TokenCounter;

const CHECK_EVERY: Duration = Duration::from_secs(3);
const COUNT_TOKENS_EVERY: Duration = Duration::from_secs(30);
const HEARTBEAT_EVERY: Duration = Duration::from_secs(30);

#[derive(Parser)]
#[command(name = "kairos", about = "Kirim status laptop ke halaman kairos")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Atur nama dan mascot, dan buat konfigurasi kalau belum ada
    Init,
    /// Lihat atau ganti nama yang tampil
    Name { name: Option<String> },
    /// Lihat atau ganti mascot
    Mascot { mascot: Option<Mascot> },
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
    /// Tampilkan atau sembunyikan limit Claude
    Limits { action: LimitsAction },
    /// Tampilkan atau sembunyikan total online hari ini
    Today { visibility: Visibility },
    /// Tampilkan atau sembunyikan token Claude hari ini
    Tokens { visibility: Visibility },
    /// Tampilkan atau sembunyikan jumlah orang yang lagi liat halaman
    Viewers { visibility: Visibility },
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
    /// Atur aplikasi yang boleh tampil
    App {
        #[command(subcommand)]
        action: AppAction,
    },
    /// Pasang atau lepas hook di Claude Code
    Claude {
        #[command(subcommand)]
        action: ClaudeAction,
    },
    /// Terima kejadian dari hook Claude Code
    #[command(hide = true)]
    Hook,
    /// Terima project dan bahasa dari extension editor
    #[command(hide = true)]
    Editor,
    /// Buka halaman pengaturan, hanya untuk laptop ini
    Web,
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

#[derive(Subcommand)]
enum ClaudeAction {
    /// Pasang hook, setelah menunjukkan perubahannya
    Install {
        /// Langsung pasang tanpa bertanya
        #[arg(short, long)]
        yes: bool,
    },
    /// Lepas hook yang dipasang kairos
    Uninstall {
        /// Langsung lepas tanpa bertanya
        #[arg(short, long)]
        yes: bool,
    },
}

#[derive(Subcommand)]
enum AppAction {
    /// Tampilkan semua aplikasi, kecuali yang disembunyikan
    Auto { mode: Visibility },
    /// Jangan pernah tampilkan aplikasi ini
    Hide { name: String },
    /// Batalkan hide
    Unhide { name: String },
    /// Izinkan aplikasi yang kamu buka dalam 5 detik
    Add {
        /// Nama yang tampil, bawaannya nama aplikasi
        #[arg(long)]
        name: Option<String>,
        /// Hitung sebagai ngoding
        #[arg(long)]
        editor: bool,
    },
    /// Sembunyikan lagi, pakai nama dari `kairos app list`
    Remove { name: String },
    /// Lihat pengaturan aplikasi
    List,
}

#[derive(Clone, Copy, PartialEq, ValueEnum)]
enum Visibility {
    On,
    Off,
}

#[derive(Clone, Copy, ValueEnum)]
enum LimitsAction {
    On,
    Off,
    /// Terima data statusline Claude Code
    #[value(hide = true)]
    Record,
}

fn main() -> Result<()> {
    match Cli::parse().command {
        Command::Init => init(),
        Command::Name { name: None } => {
            println!("{}", Control::load()?.profile.unwrap_or_default().name);
            Ok(())
        }
        Command::Name { name: Some(name) } => {
            let mut profile = Control::load()?.profile.unwrap_or_default();
            profile.rename(&name)?;
            change(|control| control.profile = Some(profile))
        }
        Command::Mascot { mascot: None } => {
            let current = Control::load()?.profile.unwrap_or_default().mascot;
            for mascot in Mascot::value_variants() {
                println!("{} {}", if *mascot == current { "*" } else { " " }, mascot.id());
            }
            Ok(())
        }
        Command::Mascot { mascot: Some(mascot) } => {
            change(|control| control.profile.get_or_insert_default().mascot = mascot)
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
        Command::Limits { action } => match action {
            LimitsAction::On => change(|control| control.shows_limits = true),
            LimitsAction::Off => change(|control| control.shows_limits = false),
            LimitsAction::Record => {
                // The status line must never notice a problem here...
                let _ = limits::record();
                Ok(())
            }
        },
        Command::Today { visibility } => change(|control| control.shows_today = visibility == Visibility::On),
        Command::Tokens { visibility } => change(|control| control.shows_tokens = visibility == Visibility::On),
        Command::Viewers { visibility } => change(|control| control.shows_viewers = visibility == Visibility::On),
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
        Command::App { action } => app(action),
        Command::Claude { action } => {
            let (input, output) = (&mut io::stdin().lock(), &mut io::stdout());
            match action {
                ClaudeAction::Install { yes } => claude_settings::install(yes, input, output),
                ClaudeAction::Uninstall { yes } => claude_settings::uninstall(yes, input, output),
            }
        }
        Command::Hook => {
            // Claude Code must never notice a problem here...
            let _ = claude::record();
            Ok(())
        }
        Command::Editor => editor::record(),
        Command::Web => web::serve(),
        Command::Preview => {
            let control = Control::load()?;
            let report = Report::collect(&control, &Config::load()?);
            println!("{}", serde_json::to_string_pretty(&report)?);
            remind_if_paused(&control);
            Ok(())
        }
    }
}

fn init() -> Result<()> {
    let is_configured = Config::exists()?;
    if is_configured {
        Config::load()?;
    }

    let current = Control::load()?.profile.unwrap_or_default();
    let profile = Profile::ask(current, &mut io::stdin().lock(), &mut io::stdout())?;

    if is_configured {
        return change(|control| control.profile = Some(profile));
    }

    let path = Config::create()?;
    let mut control = Control::load()?;
    control.profile = Some(profile);
    control.save()?;

    println!("Konfigurasi dibuat di {}", path.display());
    println!("Salin token di dalamnya ke KAIROS_TOKEN pada .env server.");
    Ok(())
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

fn app(action: AppAction) -> Result<()> {
    match action {
        AppAction::Add { name, editor } => {
            ensure!(
                sensors::focused_app().is_ok(),
                "extension GNOME belum aktif. Kalau baru dipasang, logout lalu login lagi"
            );
            println!("Buka aplikasinya sekarang, dibaca dalam 5 detik...");
            thread::sleep(Duration::from_secs(5));

            let focused = sensors::focused_app()?.context("tidak ada aplikasi yang aktif")?;
            let name = name.unwrap_or(focused.name);
            let mut control = Control::load()?;
            control.allow_app(focused.id, &name, editor)?;
            println!("{name} boleh tampil.");
            change(|saved| saved.apps = control.apps)
        }
        AppAction::Remove { name } => {
            let is_allowed = Control::load()?.apps.values().any(|app| app.name == name);
            ensure!(is_allowed, "{name} tidak ada di daftar, cek `kairos app list`");
            change(|control| control.apps.retain(|_, app| app.name != name))
        }
        AppAction::Auto { mode } => change(|control| control.shows_all_apps = mode == Visibility::On),
        AppAction::Hide { name } => change(|control| control.hide_app(&name)),
        AppAction::Unhide { name } => change(|control| control.unhide_app(&name)),
        AppAction::List => {
            let control = Control::load()?;
            println!("Otomatis: {}", if control.shows_all_apps { "on" } else { "off" });

            for app in control.apps.values() {
                println!(
                    "Diizinkan: {}{}",
                    app.name,
                    if app.is_editor { " (editor)" } else { "" }
                );
            }
            for name in &control.hidden_apps {
                println!("Disembunyikan: {name}");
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
    let mut today = OnlineToday::load();
    let mut checked_at = Instant::now();
    let mut tokens = TokenCounter::new()?;
    let mut counted_at: Option<Instant> = None;

    loop {
        if counted_at.is_none_or(|at| at.elapsed() >= COUNT_TOKENS_EVERY) {
            tokens.refresh()?;
            counted_at = Some(Instant::now());
        }

        // An unreadable control file may be hiding a pause, so share nothing...
        let mut report =
            Control::load().map_or_else(|_| Report::offline(), |control| Report::collect(&control, config));
        if let Some((last, _)) = &sent {
            report.steady(last);
        }

        let elapsed = checked_at.elapsed();
        checked_at = Instant::now();
        if report.is_online() {
            today.add(elapsed)?;
        }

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
    let control = save(|control| {
        apply(control);
        Ok(())
    })?;

    send(&control).context("perubahan tersimpan, tapi server belum bisa dihubungi")?;
    println!("Tersimpan dan terkirim.");
    remind_if_paused(&control);

    Ok(())
}

fn save(apply: impl FnOnce(&mut Control) -> Result<()>) -> Result<Control> {
    Config::load()?;
    let mut control = Control::load()?;
    apply(&mut control)?;
    control.save()?;

    Ok(control)
}

fn send(control: &Control) -> Result<()> {
    let config = Config::load()?;

    Report::collect(control, &config).send(&config)
}

fn remind_if_paused(control: &Control) {
    if control.paused {
        eprintln!("Sedang pause: halaman tampil offline. Jalankan `kairos resume` untuk aktif lagi.");
    }
}
