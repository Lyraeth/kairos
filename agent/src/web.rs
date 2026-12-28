use std::env;
use std::io::Read;
use std::path::PathBuf;
use std::time::{Duration, SystemTime};

use anyhow::{Context, Result, anyhow, ensure};
use serde::{Deserialize, Serialize};
use tiny_http::{Header, Method, Request, Response, Server, StatusCode};

use crate::config::{self, Config};
use crate::control::{Control, Note, real_folder};
use crate::language::{Language, tr};
use crate::profile::{Mascot, Profile};
use crate::today::OnlineToday;

const BODY_LIMIT: u64 = 16 * 1024;
const PAGE: &str = include_str!("../web/index.html");
const SCRIPT: &str = include_str!("../web/app.js");
const STYLE: &str = include_str!("../web/style.css");
const POLICY: &str = "default-src 'none'; script-src 'self'; style-src 'self'; connect-src 'self'; \
                      base-uri 'none'; form-action 'none'; frame-ancestors 'none'";

/// One change made on the settings page.
#[derive(Deserialize)]
#[serde(tag = "change", rename_all = "snake_case", deny_unknown_fields)]
enum Change {
    Language { language: Language },
    Profile { name: String, mascot: Mascot },
    Note { text: String, minutes: Option<u32> },
    ClearNote,
    Paused { on: bool },
    Music { on: bool },
    Limits { on: bool },
    Today { on: bool },
    Tokens { on: bool },
    Viewers { on: bool },
    Seasons { on: bool },
    AllApps { on: bool },
    RoomProjects { on: bool },
    AddProject { folder: String, name: Option<String> },
    RemoveProject { folder: PathBuf },
    RemoveApp { id: String },
    HideApp { name: String },
    UnhideApp { name: String },
}

/// Everything the settings page shows.
#[derive(Serialize)]
struct Settings {
    language: Language,
    profile: Profile,
    note: Option<CurrentNote>,
    paused: bool,
    music: bool,
    limits: bool,
    today: bool,
    tokens: bool,
    viewers: bool,
    seasons: bool,
    all_apps: bool,
    room_projects: bool,
    online_minutes: u64,
    projects: Vec<Project>,
    apps: Vec<App>,
    hidden_apps: Vec<String>,
    /// Why the page may still show the old settings, although the change was saved.
    warning: Option<String>,
}

#[derive(Serialize)]
struct CurrentNote {
    text: String,
    minutes_left: Option<u64>,
}

#[derive(Serialize)]
struct Project {
    folder: String,
    name: String,
}

#[derive(Serialize)]
struct App {
    id: String,
    name: String,
    is_editor: bool,
}

type Reply = Response<std::io::Cursor<Vec<u8>>>;

/// Serves the settings page to this computer until Ctrl+C.
pub fn serve() -> Result<()> {
    Config::load()?;

    let server = Server::http("127.0.0.1:0").map_err(|error| {
        anyhow!(tr!(
            "could not open the page: {error}",
            "tidak bisa membuka halaman: {error}"
        ))
    })?;
    let address = server.server_addr().to_string();
    let code = config::random_token()?;

    // Browsers never send what follows the `#`, so the code stays out of logs and other sites' reach...
    println!(
        "{}",
        tr!("Open http://{address}/#{code}", "Buka http://{address}/#{code}")
    );
    println!(
        "{}",
        tr!(
            "This address is secret and works until you press Ctrl+C.",
            "Alamat ini rahasia dan berlaku sampai kamu tekan Ctrl+C."
        )
    );

    for mut request in server.incoming_requests() {
        // The language may have changed in the terminal meanwhile...
        if let Ok(control) = Control::load() {
            control.language.use_everywhere();
        }
        let reply = respond(&mut request, &address, &code);
        let _ = request.respond(reply);
    }

    Ok(())
}

fn respond(request: &mut Request, address: &str, code: &str) -> Reply {
    // Another site can point its own domain at this computer, but can't forge the host...
    if header(request, "host") != Some(address) {
        return failure(403, &tr!("unknown address", "alamat tidak dikenal"));
    }

    match (request.method(), request.url()) {
        (Method::Get, "/") => reply(200, "text/html", PAGE),
        (Method::Get, "/app.js") => reply(200, "text/javascript", SCRIPT),
        (Method::Get, "/style.css") => reply(200, "text/css", STYLE),
        (Method::Get | Method::Post, "/settings") if !knows_code(request, code) => failure(
            403,
            &tr!(
                "wrong code, open the address from the terminal again",
                "kode salah, buka lagi alamat dari terminal"
            ),
        ),
        (Method::Get, "/settings") => settings(Control::load(), None),
        (Method::Post, "/settings") => update(request),
        _ => failure(404, &tr!("not found", "tidak ditemukan")),
    }
}

fn update(request: &mut Request) -> Reply {
    let mut body = Vec::new();
    let change = request
        .as_reader()
        .take(BODY_LIMIT)
        .read_to_end(&mut body)
        .map_err(anyhow::Error::from)
        .and_then(|_| {
            serde_json::from_slice::<Change>(&body).with_context(|| tr!("unknown change", "perubahan tidak dikenal"))
        });
    let control = change.and_then(|change| crate::save(|control| change.apply(control)));
    let warning = control
        .as_ref()
        .ok()
        .and_then(|control| crate::send(control).err())
        .map(|error| error.to_string());

    settings(control, warning)
}

fn settings(control: Result<Control>, warning: Option<String>) -> Reply {
    match control {
        Ok(control) => {
            let settings = Settings::new(control, warning);
            reply(
                200,
                "application/json",
                &serde_json::to_string(&settings).unwrap_or_default(),
            )
        }
        Err(error) => failure(422, &error.to_string()),
    }
}

impl Change {
    fn apply(self, control: &mut Control) -> Result<()> {
        match self {
            Self::Language { language } => {
                control.language = language;
                language.use_everywhere();
            }
            Self::Profile { name, mascot } => {
                let mut profile = control.profile.clone().unwrap_or_default();
                profile.rename(&name)?;
                profile.mascot = mascot;
                control.profile = Some(profile);
            }
            Self::Note { text, minutes } => {
                ensure!(
                    minutes != Some(0),
                    tr!("the duration must be at least 1 minute", "durasi minimal 1 menit")
                );
                let lasts = minutes.map(|minutes| Duration::from_secs(u64::from(minutes) * 60));
                control.note = Some(Note::new(&text, lasts)?);
            }
            Self::ClearNote => control.note = None,
            Self::Paused { on } => control.paused = on,
            Self::Music { on } => control.music_hidden = !on,
            Self::Limits { on } => control.shows_limits = on,
            Self::Today { on } => control.shows_today = on,
            Self::Tokens { on } => control.shows_tokens = on,
            Self::Viewers { on } => control.shows_viewers = on,
            Self::Seasons { on } => control.profile.get_or_insert_default().set_hats(on),
            Self::AllApps { on } => control.shows_all_apps = on,
            Self::RoomProjects { on } => control.names_projects_in_rooms = on,
            Self::AddProject { folder, name } => {
                let name = name.filter(|name| !name.trim().is_empty());
                control.allow_project(existing_folder(&folder)?, name)?;
            }
            Self::RemoveProject { folder } => {
                control.projects.remove(&folder);
            }
            Self::RemoveApp { id } => {
                control.apps.remove(&id);
            }
            Self::HideApp { name } => {
                ensure!(
                    !name.trim().is_empty(),
                    tr!("the app name is empty", "nama aplikasi kosong")
                );
                control.hide_app(&name);
            }
            Self::UnhideApp { name } => control.unhide_app(&name),
        }

        Ok(())
    }
}

impl Settings {
    fn new(control: Control, warning: Option<String>) -> Self {
        let now = SystemTime::now();
        let note = control.note.as_ref().and_then(|note| {
            Some(CurrentNote {
                text: note.text_at(now)?.into(),
                minutes_left: note.remaining_at(now).map(|left| left.as_secs().div_ceil(60)),
            })
        });

        Self {
            language: control.language,
            note,
            paused: control.paused,
            music: !control.music_hidden,
            limits: control.shows_limits,
            today: control.shows_today,
            tokens: control.shows_tokens,
            viewers: control.shows_viewers,
            seasons: control.profile.as_ref().is_none_or(Profile::has_hats),
            all_apps: control.shows_all_apps,
            room_projects: control.names_projects_in_rooms,
            online_minutes: OnlineToday::load().minutes(),
            profile: control.profile.unwrap_or_default(),
            projects: control
                .projects
                .into_iter()
                .map(|(folder, name)| Project {
                    folder: folder.display().to_string(),
                    name,
                })
                .collect(),
            apps: control
                .apps
                .into_iter()
                .map(|(id, app)| App {
                    id,
                    name: app.name,
                    is_editor: app.is_editor,
                })
                .collect(),
            hidden_apps: control.hidden_apps.into_iter().collect(),
            warning,
        }
    }
}

fn existing_folder(folder: &str) -> Result<PathBuf> {
    let folder = folder.trim();
    let path = match (folder.strip_prefix("~/"), env::home_dir()) {
        (Some(rest), Some(home)) => home.join(rest),
        _ => PathBuf::from(folder),
    };
    ensure!(
        path.is_absolute(),
        tr!(
            "write the full folder address, such as ~/projects/kairos",
            "tulis alamat folder lengkap, misalnya ~/projects/kairos"
        )
    );

    let path = real_folder(&path).with_context(|| tr!("the folder was not found", "folder tidak ditemukan"))?;
    ensure!(path.is_dir(), tr!("that is not a folder", "itu bukan folder"));

    Ok(path)
}

fn knows_code(request: &Request, code: &str) -> bool {
    header(request, "x-kairos-code") == Some(code)
}

fn header<'a>(request: &'a Request, name: &'static str) -> Option<&'a str> {
    request
        .headers()
        .iter()
        .find(|header| header.field.equiv(name))
        .map(|header| header.value.as_str())
}

fn failure(status: u16, message: &str) -> Reply {
    let body = serde_json::json!({ "error": message }).to_string();

    reply(status, "application/json", &body)
}

fn reply(status: u16, kind: &str, body: &str) -> Reply {
    let kind = format!("{kind}; charset=utf-8");
    let headers = [
        ("content-type", kind.as_str()),
        ("content-security-policy", POLICY),
        ("cache-control", "no-store"),
        ("referrer-policy", "no-referrer"),
        ("x-content-type-options", "nosniff"),
    ];

    headers.into_iter().fold(
        Response::from_string(body).with_status_code(StatusCode(status)),
        |response, (name, value)| match Header::from_bytes(name, value) {
            Ok(header) => response.with_header(header),
            Err(()) => response,
        },
    )
}
