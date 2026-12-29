#[cfg(windows)]
mod autostart;
mod codex_limits;
mod config;
mod control;
mod dashboard;
mod editor;
mod hooks;
mod language;
mod limits;
mod pace;
#[cfg(target_os = "linux")]
mod panel;
mod profile;
mod prompt;
mod report;
mod rooms;
mod sensors;
#[cfg_attr(windows, path = "service_windows.rs")]
mod service;
mod sessions;
mod status;
mod today;
mod tokens;
mod transcripts;
#[cfg_attr(windows, path = "update_windows.rs")]
mod update;
mod web;

use std::path::PathBuf;
use std::sync::mpsc::{self, RecvTimeoutError};
use std::time::{Duration, Instant};
use std::{env, io, panic, process, thread};

use anyhow::{Context, Result, ensure};
use clap::{CommandFactory, FromArgMatches, Parser, Subcommand, ValueEnum};

use crate::config::Config;
use crate::control::{Control, Note};
use crate::language::{Language, tr};
use crate::profile::{Mascot, Profile};
use crate::report::Report;
use crate::rooms::Rooms;
use crate::sessions::Tool;
use crate::status::{Delivery, RunningAgent};
use crate::today::OnlineToday;
use crate::tokens::TokenCounter;

const CHECK_EVERY: Duration = Duration::from_secs(3);
const COUNT_TOKENS_EVERY: Duration = Duration::from_secs(30);
const HEARTBEAT_EVERY: Duration = Duration::from_secs(30);

#[derive(Parser)]
#[command(name = "kairos", about = "Share what you are doing on your kairos page")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Choose a name and mascot, and create the configuration if there is none
    Init,
    /// Show or change the name on the page
    Name { name: Option<String> },
    /// Show or change the mascot
    Mascot { mascot: Option<Mascot> },
    /// Let the mascot dress up for Christmas and New Year, or not
    Seasons { visibility: Visibility },
    /// Show or change the language of the commands and settings page
    Language { language: Option<Language> },
    /// Run the agent in the background, now and at every login
    Start,
    /// Stop the agent and its autostart
    Stop,
    /// Run the agent in this terminal
    Run,
    /// Appear offline and stop sharing
    Pause,
    /// Start sharing again
    Resume,
    /// Show or hide music
    Music { visibility: Visibility },
    /// Show or hide Claude and Codex limits
    Limits { action: LimitsAction },
    /// Show or hide how long you have been online today
    Today { visibility: Visibility },
    /// Show or hide the tokens Claude used today
    Tokens { visibility: Visibility },
    /// Show or hide how many people are watching the page
    Viewers { visibility: Visibility },
    /// Show the agent and every setting, or set a status message
    Status {
        message: Option<String>,
        /// Remove the status message
        #[arg(long, conflicts_with = "message")]
        clear: bool,
        /// Remove it automatically after this long, such as 30m or 1h30m
        #[arg(long = "for", value_parser = control::parse_duration, requires = "message")]
        duration: Option<Duration>,
    },
    /// Choose which projects may be named
    Project {
        #[command(subcommand)]
        action: ProjectAction,
    },
    /// Choose which apps may be shown
    App {
        #[command(subcommand)]
        action: AppAction,
    },
    /// Join a room with its invite code
    Join {
        /// The room server's address
        server: String,
        /// The invite code
        code: String,
    },
    /// Leave a room and stop sending to it
    Leave { room: String },
    /// Open or list your rooms
    Room {
        #[command(subcommand)]
        action: RoomAction,
    },
    /// Add or remove the Claude Code hooks
    Claude {
        #[command(subcommand)]
        action: HooksAction,
    },
    /// Add or remove the Codex hooks
    Codex {
        #[command(subcommand)]
        action: HooksAction,
    },
    /// Get the newest version, and build and install it
    Update {
        /// Where the kairos repository is, if it was moved
        #[arg(long)]
        folder: Option<PathBuf>,
        /// Update without asking
        #[arg(short, long)]
        yes: bool,
    },
    /// Record an event from a hook
    #[command(hide = true)]
    Hook {
        #[arg(default_value = "claude")]
        tool: Tool,
    },
    /// Record the project and language from an editor extension
    #[command(hide = true)]
    Editor,
    /// Open the settings page, only for this computer
    Web,
    /// Watch your stats live in this terminal
    Dashboard,
    /// Print exactly what is being sent
    Preview {
        /// Print what rooms get instead
        #[arg(long)]
        room: bool,
    },
}

#[derive(Subcommand)]
enum RoomAction {
    /// Get a link that opens the room in your browser
    Open {
        /// Not needed when you are in one room
        room: Option<String>,
    },
    /// List the rooms you joined
    List,
}

#[derive(Subcommand)]
enum ProjectAction {
    /// Allow a folder, this one by default
    Add {
        folder: Option<PathBuf>,
        /// The name to show, the folder's by default
        #[arg(long)]
        name: Option<String>,
    },
    /// Make it private again
    Remove { folder: Option<PathBuf> },
    /// Name the allowed projects in rooms too, or not
    Rooms { visibility: Visibility },
    /// List the allowed projects
    List,
}

#[derive(Subcommand)]
enum HooksAction {
    /// Add the hooks, after showing the changes
    Install {
        /// Add them without asking
        #[arg(short, long)]
        yes: bool,
    },
    /// Remove the hooks kairos added
    Uninstall {
        /// Remove them without asking
        #[arg(short, long)]
        yes: bool,
    },
}

#[derive(Subcommand)]
enum AppAction {
    /// Show every app, except the hidden ones
    Auto { mode: Visibility },
    /// Never show this app
    Hide { name: String },
    /// Undo hide
    Unhide { name: String },
    /// Allow the app you open within 5 seconds
    Add {
        /// The name to show, the app's by default
        #[arg(long)]
        name: Option<String>,
        /// Count it as coding
        #[arg(long)]
        editor: bool,
    },
    /// Hide it again, by its name in `kairos app list`
    Remove { name: String },
    /// Show the app settings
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
    /// Record the input of the Claude Code status line
    #[value(hide = true)]
    Record,
}

fn main() -> Result<()> {
    exit_quietly_when_output_closes();

    // An unreadable file is reported by the command that needs it...
    Control::load().unwrap_or_default().language.use_everywhere();
    let matches = language::translate_help(Cli::command()).get_matches();

    match Cli::from_arg_matches(&matches)?.command {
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
        Command::Seasons { visibility } => change(|control| {
            let profile = control.profile.get_or_insert_default();
            profile.set_hats(visibility == Visibility::On);
        }),
        Command::Language { language: None } => {
            let current = Control::load()?.language;
            for language in Language::value_variants() {
                println!("{} {}", if *language == current { "*" } else { " " }, language.label());
            }
            Ok(())
        }
        Command::Language {
            language: Some(language),
        } => {
            save(|control| {
                control.language = language;
                Ok(())
            })?;
            language.use_everywhere();
            println!("{}", tr!("Now in English.", "Sekarang pakai bahasa Indonesia."));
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
        Command::Join { server, code } => {
            prepare_for_rooms()?;
            rooms::join(&server, &code)
        }
        Command::Leave { room } => rooms::leave(&room),
        Command::Room { action } => match action {
            RoomAction::Open { room } => rooms::open(room.as_deref()),
            RoomAction::List => rooms::list(),
        },
        Command::Claude { action } => change_hooks(Tool::Claude, action),
        Command::Codex { action } => change_hooks(Tool::Codex, action),
        Command::Update { folder, yes } => update::run(folder, yes),
        Command::Hook { tool } => {
            // The tool must never notice a problem here...
            let _ = sessions::record(tool);
            Ok(())
        }
        Command::Editor => editor::record(),
        Command::Web => web::serve(),
        Command::Dashboard => dashboard::show(),
        Command::Preview { room } => {
            let control = Control::load()?;
            let mut report = Report::collect(&control, &Config::load()?, &mut codex_limits::Reader::default());
            if room {
                report = report.for_rooms(control.names_projects_in_rooms);
            }
            println!("{}", serde_json::to_string_pretty(&report)?);
            remind_if_paused(&control);
            Ok(())
        }
    }
}

fn change_hooks(tool: Tool, action: HooksAction) -> Result<()> {
    let (input, output) = (&mut io::stdin().lock(), &mut io::stdout());

    match action {
        HooksAction::Install { yes } => hooks::install(tool, yes, input, output),
        HooksAction::Uninstall { yes } => hooks::uninstall(tool, yes, input, output),
    }
}

/// Programs like `head` stop reading early, which `println!` would report as a crash.
fn exit_quietly_when_output_closes() {
    let report = panic::take_hook();

    panic::set_hook(Box::new(move |panic| {
        // Windows words it in its own language, with one of several error codes...
        let is_closed_output = panic.payload_as_str().is_some_and(|message| {
            message.starts_with("failed printing to") && (cfg!(windows) || message.contains("Broken pipe"))
        });
        if is_closed_output {
            process::exit(0);
        }

        report(panic);
    }));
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

    // The server only runs on Linux, so a page of one's own can't be on this computer...
    if cfg!(windows) {
        let path = Config::create_without_page()?;
        save(|control| {
            control.profile = Some(profile);
            Ok(())
        })?;
        println!(
            "{}",
            tr!("Configuration created at {}. Join a room with `kairos join`.", "Konfigurasi dibuat di {}. Gabung ke room dengan `kairos join`."; path.display())
        );
        return Ok(());
    }

    let path = Config::create()?;
    let mut control = Control::load()?;
    control.profile = Some(profile);
    control.save()?;

    println!(
        "{}",
        tr!("Configuration created at {}", "Konfigurasi dibuat di {}"; path.display())
    );
    println!(
        "{}",
        tr!(
            "For development, copy its token to KAIROS_TOKEN in the server's .env. deploy/install.sh does it for you.",
            "Untuk development, salin token di dalamnya ke KAIROS_TOKEN pada .env server. deploy/install.sh mengisinya sendiri."
        )
    );
    Ok(())
}

/// Lets someone who only wants to share with rooms join without `kairos init`.
fn prepare_for_rooms() -> Result<()> {
    if Config::exists()? {
        return Config::load().map(drop);
    }

    let profile = match Control::load()?.profile {
        Some(profile) => profile,
        None => Profile::ask(Profile::default(), &mut io::stdin().lock(), &mut io::stdout())?,
    };
    Config::create_without_page()?;
    save(|control| {
        control.profile = Some(profile);
        Ok(())
    })?;

    Ok(())
}

fn project(action: ProjectAction) -> Result<()> {
    let resolve = |folder: Option<PathBuf>| -> Result<PathBuf> {
        let folder = folder.map_or_else(env::current_dir, Ok)?;
        Ok(control::real_folder(&folder).unwrap_or(folder))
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
        ProjectAction::Rooms { visibility } => {
            change(|control| control.names_projects_in_rooms = visibility == Visibility::On)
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
                tr!(
                    "the GNOME extension is not active. If you just installed it, log out and back in",
                    "extension GNOME belum aktif. Kalau baru dipasang, logout lalu login lagi"
                )
            );
            println!(
                "{}",
                tr!(
                    "Open the app now, it will be read in 5 seconds...",
                    "Buka aplikasinya sekarang, dibaca dalam 5 detik..."
                )
            );
            thread::sleep(Duration::from_secs(5));

            let focused =
                sensors::focused_app()?.with_context(|| tr!("no app is in focus", "tidak ada aplikasi yang aktif"))?;
            let name = name.unwrap_or(focused.name);
            let mut control = Control::load()?;
            control.allow_app(focused.id, &name, editor)?;
            println!("{}", tr!("{name} may be shown.", "{name} boleh tampil."));
            change(|saved| saved.apps = control.apps)
        }
        AppAction::Remove { name } => {
            let is_allowed = Control::load()?.apps.values().any(|app| app.name == name);
            ensure!(
                is_allowed,
                tr!(
                    "{name} is not in the list, check `kairos app list`",
                    "{name} tidak ada di daftar, cek `kairos app list`"
                )
            );
            change(|control| control.apps.retain(|_, app| app.name != name))
        }
        AppAction::Auto { mode } => change(|control| control.shows_all_apps = mode == Visibility::On),
        AppAction::Hide { name } => change(|control| control.hide_app(&name)),
        AppAction::Unhide { name } => change(|control| control.unhide_app(&name)),
        AppAction::List => {
            let control = Control::load()?;
            println!(
                "{}: {}",
                tr!("Automatic", "Otomatis"),
                if control.shows_all_apps { "on" } else { "off" }
            );

            for app in control.apps.values() {
                println!(
                    "{}: {}{}",
                    tr!("Allowed", "Diizinkan"),
                    app.name,
                    if app.is_editor { " (editor)" } else { "" }
                );
            }
            for name in &control.hidden_apps {
                println!("{}", tr!("Hidden: {name}", "Disembunyikan: {name}"));
            }
            Ok(())
        }
    }
}

fn run(config: &Config) -> Result<()> {
    let _running = RunningAgent::claim()?;
    let (stop, stopped) = mpsc::channel();
    #[cfg(windows)]
    service::when_asked_to_stop(stop.clone())?;
    ctrlc::set_handler(move || {
        let _ = stop.send(());
    })?;

    if config.has_page() {
        println!(
            "{}",
            tr!("The agent is running and sends to {}. Press Ctrl+C to stop.", "Agent jalan, mengirim ke {}. Tekan Ctrl+C untuk berhenti."; config.server)
        );
    } else {
        println!(
            "{}",
            tr!(
                "The agent is running and sends to your rooms. Press Ctrl+C to stop.",
                "Agent jalan, mengirim ke room kamu. Tekan Ctrl+C untuk berhenti."
            )
        );
    }
    if let Ok(control) = Control::load() {
        remind_if_paused(&control);
    }

    let mut sent: Option<(Report, Instant)> = None;
    let mut failing = false;
    let mut today = OnlineToday::load();
    let mut checked_at = Instant::now();
    let mut tokens = TokenCounter::new()?;
    let mut codex = codex_limits::Reader::default();
    let mut counted_at: Option<Instant> = None;
    let mut rooms = Rooms::default();

    loop {
        if counted_at.is_none_or(|at| at.elapsed() >= COUNT_TOKENS_EVERY) {
            tokens.refresh()?;
            counted_at = Some(Instant::now());
        }

        // An unreadable control file may be hiding a pause, so share nothing...
        let control = Control::load();
        let mut report = control.as_ref().map_or_else(
            |_| Report::offline(),
            |control| Report::collect(control, config, &mut codex),
        );
        if let Some((last, _)) = &sent {
            report.steady(last);
        }

        let elapsed = checked_at.elapsed();
        checked_at = Instant::now();
        if report.is_online() {
            today.add(elapsed)?;
        }

        #[cfg(target_os = "linux")]
        let highlights = report.highlights();
        let is_in_rooms = rooms.send(
            &report,
            control.as_ref().is_ok_and(|control| control.names_projects_in_rooms),
        );
        if is_in_rooms && !config.has_page() {
            Delivery::record()?;
        }

        if is_due(&report, sent.as_ref()) {
            match report.send(config) {
                Ok(()) => {
                    if failing {
                        eprintln!("{}", tr!("Connected to the server again.", "Terhubung lagi ke server."));
                    }
                    failing = false;
                    if config.has_page() {
                        Delivery::record()?;
                    }
                    sent = Some((report, Instant::now()));
                }
                Err(error) => {
                    if !failing {
                        eprintln!(
                            "{}",
                            tr!(
                                "Could not send the status, will try again: {error:#}",
                                "Gagal mengirim status, akan dicoba lagi: {error:#}"
                            )
                        );
                    }
                    failing = true;
                }
            }
        }

        #[cfg(target_os = "linux")]
        if let (Ok(control), true) = (&control, config.has_page()) {
            // The panel is only an extra, and hides itself when nothing arrives...
            let _ = panel::show(control, config, highlights);
        }

        match stopped.recv_timeout(CHECK_EVERY) {
            Err(RecvTimeoutError::Timeout) => {}
            _ => {
                rooms.say_goodbye();
                return Report::offline().send(config);
            }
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

    send_saved(&control)?;
    if Config::load()?.has_page() {
        println!("{}", tr!("Saved and sent.", "Tersimpan dan terkirim."));
    } else {
        println!("{}", tr!("Saved.", "Tersimpan."));
    }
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

/// Sends a change that was just saved, and says so when that fails.
fn send_saved(control: &Control) -> Result<()> {
    send(control).with_context(|| {
        tr!(
            "saved, but the server could not be reached",
            "perubahan tersimpan, tapi server belum bisa dihubungi"
        )
    })
}

fn send(control: &Control) -> Result<()> {
    let config = Config::load()?;

    Report::collect(control, &config, &mut codex_limits::Reader::default()).send(&config)
}

fn remind_if_paused(control: &Control) {
    if control.paused {
        eprintln!(
            "{}",
            tr!(
                "Paused: the page shows you offline. Run `kairos resume` to share again.",
                "Sedang pause: halaman tampil offline. Jalankan `kairos resume` untuk aktif lagi."
            )
        );
    }
}
