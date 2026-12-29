use std::fmt::Display;
use std::fs::{self, File, TryLockError};
use std::time::{Duration, SystemTime};

use anyhow::{Context, Result, bail};
use jiff::tz::TimeZone;
use jiff::{SignedDuration, Timestamp};
use serde::Deserialize;
use serde::de::DeserializeOwned;

use crate::codex_limits;
use crate::config::{self, Config};
use crate::control::Control;
use crate::language::tr;
use crate::limits::{self, Limits, Window};
use crate::pace::{self, Outlook, Pace};
use crate::profile::Profile;
use crate::report::Report;
use crate::rooms::Membership;
use crate::sensors;
use crate::sessions::{self, Activity};
use crate::today::OnlineToday;
use crate::tokens;

/// How long the server keeps showing a report without hearing from the agent again.
const EXPIRES_AFTER: Duration = Duration::from_secs(90);

/// Held while the agent runs. The system releases the lock even if the agent crashes.
pub struct RunningAgent {
    _lock: File,
}

impl RunningAgent {
    pub fn claim() -> Result<Self> {
        let lock = lock_file()?;

        match lock.try_lock() {
            Ok(()) => Ok(Self { _lock: lock }),
            Err(TryLockError::WouldBlock) => bail!(tr!(
                "the agent is already running somewhere else",
                "agent sudah jalan di tempat lain"
            )),
            Err(TryLockError::Error(error)) => {
                Err(error).with_context(|| tr!("could not lock agent.lock", "tidak bisa mengunci agent.lock"))
            }
        }
    }

    pub fn exists() -> Result<bool> {
        Ok(matches!(lock_file()?.try_lock_shared(), Err(TryLockError::WouldBlock)))
    }
}

/// The last time the server, or a room for someone without a page, accepted a report from the running agent.
pub struct Delivery;

impl Delivery {
    pub fn record() -> Result<()> {
        config::private_file()
            .create(true)
            .truncate(true)
            .open(config::directory()?.join("last-sent"))
            .with_context(|| {
                tr!(
                    "could not record the time of sending",
                    "tidak bisa mencatat waktu kirim"
                )
            })?;

        Ok(())
    }

    fn age() -> Option<Duration> {
        let modified = fs::metadata(config::directory().ok()?.join("last-sent"))
            .ok()?
            .modified()
            .ok()?;

        SystemTime::now().duration_since(modified).ok()
    }
}

pub fn print(control: &Control, config: &Config) -> Result<()> {
    let running = RunningAgent::exists()?;
    let hidden = |value: String| tr!("{value} (private, not sent)", "{value} (privat, tidak dikirim)");
    let nothing = || tr!("none", "tidak ada");

    row(
        tr!("Profile", "Profil"),
        control.profile.as_ref().map_or_else(
            || tr!("not set, run `kairos init`", "belum diatur, jalankan `kairos init`"),
            |profile| format!("{} ({})", profile.name, profile.mascot.id()),
        ),
    );
    row(
        tr!("Seasons", "Musiman"),
        if control.profile.as_ref().is_none_or(Profile::has_hats) {
            tr!("the mascot dresses up", "mascot pakai topi")
        } else {
            tr!("no hats", "tanpa topi")
        },
    );
    row(
        "Agent",
        if running {
            tr!("running", "jalan")
        } else {
            tr!("stopped, run `kairos start`", "mati, jalankan `kairos start`")
        },
    );
    row(
        "Server",
        if !config.has_page() {
            tr!("no page of your own, only rooms", "tanpa halaman pribadi, cuma room")
        } else if server_is_up(config) {
            tr!("connected", "terhubung")
        } else {
            tr!("unreachable", "tidak bisa dihubungi")
        },
    );
    row(
        tr!("Last sent", "Terkirim"),
        Delivery::age().map_or_else(
            || tr!("never", "belum pernah"),
            |age| tr!("{} ago", "{} lalu"; describe(age)),
        ),
    );
    row(
        "Pause",
        if control.paused {
            tr!("yes, the page shows you offline", "ya, halaman tampil offline")
        } else {
            tr!("no", "tidak")
        },
    );
    row(
        tr!("Music", "Musik"),
        if control.music_hidden {
            tr!("hidden", "disembunyikan")
        } else {
            tr!("shown", "ditampilkan")
        },
    );
    row(
        tr!("Playing", "Diputar"),
        sensors::music().map_or_else(nothing, |music| music.to_string()),
    );
    row(
        tr!("App", "Aplikasi"),
        match sensors::focused_app() {
            Err(_) => tr!(
                "the GNOME extension is not active, log out and back in",
                "extension GNOME belum aktif, logout lalu login lagi"
            ),
            Ok(None) => nothing(),
            Ok(Some(focused)) => match control.public_app(&focused) {
                Some(app) => app.name,
                None => hidden(focused.name),
            },
        },
    );
    for (label, description) in ai_rows(control, &sessions::active()) {
        row(label, description);
    }
    let limits = limits::current();
    row(
        tr!("Claude use", "Limit Claude"),
        match limits {
            None => tr!(
                "nothing from the Claude Code status line yet",
                "belum ada data dari statusline Claude Code"
            ),
            Some(limits) if control.shows_limits => describe_limits(&limits),
            Some(limits) => hidden(describe_limits(&limits)),
        },
    );
    if let Some(pace) = limits.and_then(|limits| pace::current(limits.five_hour?)) {
        row(tr!("Pace", "Laju"), describe_pace(&pace, &TimeZone::system()));
    }
    if let Some(codex) = codex_limits::Reader::default().current() {
        let usage = describe_limits(&codex);
        row(
            tr!("Codex use", "Limit Codex"),
            if control.shows_limits { usage } else { hidden(usage) },
        );
    }
    let tokens = tokens::today();
    let used = tr!(
        "{} written, {} processed today",
        "{} ditulis, {} diproses hari ini";
        compact(tokens.written),
        compact(tokens.processed)
    );
    row(
        tr!("Tokens", "Token"),
        if control.shows_tokens { used } else { hidden(used) },
    );
    let online = format!(
        "online {}",
        describe(Duration::from_secs(OnlineToday::load().minutes() * 60))
    );
    row(
        tr!("Today", "Hari ini"),
        if control.shows_today { online } else { hidden(online) },
    );
    if config.has_page() {
        row(
            tr!("Viewers", "Penonton"),
            match viewers(config) {
                Err(_) => tr!(
                    "unknown, the server did not answer",
                    "tidak diketahui, server tidak menjawab"
                ),
                Ok(count) => describe_viewers(control, count),
            },
        );
    }
    let rooms = Membership::all()?;
    if !rooms.is_empty() {
        let addresses: Vec<_> = rooms.iter().map(Membership::address).collect();
        row("Rooms", addresses.join(", "));
        row(
            tr!("Projects", "Project"),
            if control.names_projects_in_rooms {
                tr!(
                    "the allowed ones are named in rooms",
                    "yang diizinkan tampil namanya di room"
                )
            } else {
                tr!("private in rooms", "privat di room")
            },
        );
    }
    row(tr!("Message", "Pesan"), describe_note(control).unwrap_or_else(nothing));
    row(tr!("Shown as", "Tampil"), visible_state(running, control, config));

    Ok(())
}

pub fn describe_note(control: &Control) -> Option<String> {
    let now = SystemTime::now();
    let note = control.note.as_ref()?;
    let text = note.text_at(now)?;

    Some(match note.remaining_at(now) {
        Some(left) => tr!("{text} (disappears in {})", "{text} (hilang dalam {})"; describe(left)),
        None => text.to_string(),
    })
}

pub fn ai_rows(control: &Control, sessions: &[sessions::Session]) -> Vec<(String, String)> {
    if sessions.is_empty() {
        return vec![("AI".into(), tr!("none", "tidak ada"))];
    }

    let now = Timestamp::now();
    sessions
        .iter()
        .map(|session| {
            let project = control
                .project_name(&session.project)
                .map_or_else(|| tr!("private project", "project privat"), Into::into);
            let activity = match session.activity {
                Activity::Working => tr!("working", "lagi kerja"),
                Activity::Permission => tr!("needs permission", "minta izin"),
                Activity::Idle => tr!("idle", "lagi jeda"),
                Activity::Waiting => tr!("waiting for an answer", "nunggu jawaban"),
            };
            let elapsed = describe(Duration::try_from(now.duration_since(session.since)).unwrap_or_default());
            (
                session.tool.name().into(),
                format!("{activity} · {elapsed} · {project}"),
            )
        })
        .collect()
}

pub fn visible_state(running: bool, control: &Control, config: &Config) -> String {
    if !running || control.paused {
        return "offline".into();
    }

    if Delivery::age().is_none_or(|age| age >= EXPIRES_AFTER) {
        return tr!(
            "offline, the last update failed (check the token and server)",
            "offline, kiriman terakhir gagal (cek token dan server)"
        );
    }

    Report::describe_state(control, config).into()
}

fn row(label: impl Display, value: impl Display) {
    println!("{label:<12} {value}");
}

pub fn server_is_up(config: &Config) -> bool {
    client()
        .get(format!("{}/up", config.server.trim_end_matches('/')))
        .call()
        .is_ok()
}

/// How many tabs follow the page live.
pub fn viewers(config: &Config) -> Result<usize> {
    #[derive(Deserialize)]
    struct Answer {
        viewers: usize,
    }

    Ok(ask_server::<Answer>(config, "/api/viewers")?.viewers)
}

pub fn describe_viewers(control: &Control, count: usize) -> String {
    if control.shows_viewers {
        tr!("{count} watching", "{count} lagi liat")
    } else {
        tr!(
            "{count} watching (private, not shown)",
            "{count} lagi liat (privat, tidak ditampilkan)"
        )
    }
}

/// Reads something only the owner may see.
pub fn ask_server<T: DeserializeOwned>(config: &Config, path: &str) -> Result<T> {
    Ok(client()
        .get(format!("{}{path}", config.server.trim_end_matches('/')))
        .header("accept", "application/json")
        .header("authorization", format!("Bearer {}", config.token))
        .call()?
        .body_mut()
        .read_json()?)
}

fn client() -> ureq::Agent {
    ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(3)))
        .max_redirects(0)
        .build()
        .into()
}

fn describe_limits(limits: &Limits) -> String {
    let gained = limits.gained_since_prompt.map_or_else(String::new, |gained| {
        tr!(
            " (+{gained}% since the last prompt)",
            " (+{gained}% sejak prompt terakhir)"
        )
    });
    let describe_window = |name: &str, window: Window, gained: &str| {
        let left = Duration::try_from(window.resets_at.duration_since(Timestamp::now())).unwrap_or_default();

        tr!("{name} {}%{gained}, resets in {}", "{name} {}%{gained}, reset {} lagi"; window.used_percentage, describe(left))
    };

    [
        (tr!("5-hour", "5 jam"), limits.five_hour, gained.as_str()),
        (tr!("weekly", "mingguan"), limits.seven_day, ""),
    ]
    .into_iter()
    .filter_map(|(name, window, gained)| Some(describe_window(&name, window?, gained)))
    .collect::<Vec<_>>()
    .join(" · ")
}

pub fn describe_pace(pace: &Pace, zone: &TimeZone) -> String {
    let gained = pace.gained;
    let rise = if pace.over == SignedDuration::from_hours(1) {
        tr!(
            "5-hour limit +{gained}% in the last hour",
            "limit 5 jam +{gained}% sejam terakhir"
        )
    } else {
        let over = describe(Duration::try_from(pace.over).unwrap_or_default());

        tr!(
            "5-hour limit +{gained}% in the last {over}",
            "limit 5 jam +{gained}% dalam {over} terakhir"
        )
    };

    match pace.outlook {
        None => rise,
        Some(Outlook::LastsUntilReset) => {
            tr!(
                "{rise}, lasts until the reset at this pace",
                "{rise}, kalau begini terus aman sampai reset"
            )
        }
        Some(Outlook::RunsOutAt(at)) => {
            let time = at.to_zoned_datetime(zone.clone()).strftime("%H:%M");

            tr!(
                "{rise}, runs out around {time} at this pace",
                "{rise}, kalau begini terus habis sekitar {time}"
            )
        }
    }
}

pub fn compact(count: u64) -> String {
    match count {
        0..1_000 => count.to_string(),
        1_000..1_000_000 => tr!("{}K", "{} rb"; count / 1_000),
        _ => tr!("{}.{}M", "{},{} jt"; count / 1_000_000, count / 100_000 % 10),
    }
}

pub fn describe(duration: Duration) -> String {
    let seconds = duration.as_secs();

    match (seconds / 3600, seconds / 60 % 60) {
        (0, 0) => tr!("{seconds}s", "{seconds} detik"),
        (0, minutes) => tr!("{minutes}m", "{minutes} menit"),
        (hours @ 0..24, minutes) => tr!("{hours}h {minutes}m", "{hours} jam {minutes} menit"),
        (hours, _) => tr!("{}d {}h", "{} hari {} jam"; hours / 24, hours % 24),
    }
}

fn lock_file() -> Result<File> {
    config::private_file()
        .read(true)
        .create(true)
        .open(config::directory()?.join("agent.lock"))
        .with_context(|| tr!("could not open agent.lock", "tidak bisa membuka agent.lock"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn large_counts_are_shortened() {
        assert_eq!(compact(999), "999");
        assert_eq!(compact(342_437), "342K");
        assert_eq!(compact(37_358_223), "37.3M");
    }

    #[test]
    fn the_pace_tells_when_the_limit_runs_out() {
        let pace = |minutes: i64, outlook: Option<Outlook>| Pace {
            gained: 8,
            over: SignedDuration::from_mins(minutes),
            outlook,
        };
        let runs_out = Some(Outlook::RunsOutAt(
            Timestamp::UNIX_EPOCH + SignedDuration::from_mins(1270),
        ));

        assert_eq!(
            describe_pace(&pace(60, runs_out), &TimeZone::UTC),
            "5-hour limit +8% in the last hour, runs out around 21:10 at this pace"
        );
        assert_eq!(
            describe_pace(&pace(5, None), &TimeZone::UTC),
            "5-hour limit +8% in the last 5m"
        );
    }

    #[test]
    fn durations_read_naturally() {
        assert_eq!(describe(Duration::from_secs(12)), "12s");
        assert_eq!(describe(Duration::from_secs(150)), "2m");
        assert_eq!(describe(Duration::from_secs(5400)), "1h 30m");
        assert_eq!(describe(Duration::from_secs(183_600)), "2d 3h");
    }
}
