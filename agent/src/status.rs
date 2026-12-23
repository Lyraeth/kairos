use std::fs::{self, File, TryLockError};
use std::time::{Duration, SystemTime};

use anyhow::{Context, Result, bail};
use jiff::Timestamp;
use serde::Deserialize;

use crate::claude::{self, Activity};
use crate::config::{self, Config};
use crate::control::Control;
use crate::limits::{self, Limits, Window};
use crate::report::Report;
use crate::sensors;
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
            Err(TryLockError::WouldBlock) => bail!("agent sudah jalan di tempat lain"),
            Err(TryLockError::Error(error)) => Err(error).context("tidak bisa mengunci agent.lock"),
        }
    }

    pub fn exists() -> Result<bool> {
        Ok(matches!(lock_file()?.try_lock_shared(), Err(TryLockError::WouldBlock)))
    }
}

/// The last time the server accepted a report from the running agent.
pub struct Delivery;

impl Delivery {
    pub fn record() -> Result<()> {
        config::private_file()
            .create(true)
            .truncate(true)
            .open(config::directory()?.join("last-sent"))
            .context("tidak bisa mencatat waktu kirim")?;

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
    let now = SystemTime::now();
    let note = control.note.as_ref().and_then(|note| {
        let text = note.text_at(now)?;

        Some(match note.remaining_at(now) {
            Some(left) => format!("{text} (hilang dalam {})", describe(left)),
            None => text.to_string(),
        })
    });

    row(
        "Profil",
        &control
            .profile
            .as_ref()
            .map_or("belum diatur, jalankan `kairos init`".into(), |profile| {
                format!("{} ({})", profile.name, profile.mascot.id())
            }),
    );
    row(
        "Agent",
        if running {
            "jalan"
        } else {
            "mati, jalankan `kairos start`"
        },
    );
    row(
        "Server",
        if server_is_up(config) {
            "terhubung"
        } else {
            "tidak bisa dihubungi"
        },
    );
    row(
        "Terkirim",
        &Delivery::age().map_or("belum pernah".into(), |age| format!("{} lalu", describe(age))),
    );
    row(
        "Pause",
        if control.paused {
            "ya, halaman tampil offline"
        } else {
            "tidak"
        },
    );
    row(
        "Musik",
        if control.music_hidden {
            "disembunyikan"
        } else {
            "ditampilkan"
        },
    );
    row(
        "Diputar",
        &sensors::music().map_or("tidak ada".into(), |music| music.to_string()),
    );
    row(
        "Aplikasi",
        &match sensors::focused_app() {
            Err(_) => "extension GNOME belum aktif, logout lalu login lagi".into(),
            Ok(None) => "tidak ada".into(),
            Ok(Some(focused)) => match control.public_app(&focused) {
                Some(app) => app.name,
                None => format!("{} (privat, tidak dikirim)", focused.name),
            },
        },
    );
    row(
        "Claude",
        &claude::sessions().first().map_or("tidak ada".into(), |session| {
            let activity = match session.activity {
                Activity::Working => "lagi kerja",
                Activity::Waiting => "nunggu jawaban",
            };
            let project = control.project_name(&session.project).unwrap_or("project privat");

            format!("{activity} di {project}")
        }),
    );
    row(
        "Limit",
        &match limits::current() {
            None => "belum ada data dari statusline Claude Code".into(),
            Some(limits) if control.shows_limits => describe_limits(&limits),
            Some(limits) => format!("{} (privat, tidak dikirim)", describe_limits(&limits)),
        },
    );
    let tokens = tokens::today();
    let used = format!(
        "{} ditulis, {} diproses hari ini",
        compact(tokens.written),
        compact(tokens.processed)
    );
    row(
        "Token",
        &if control.shows_tokens {
            used
        } else {
            format!("{used} (privat, tidak dikirim)")
        },
    );
    let online = describe(Duration::from_secs(OnlineToday::load().minutes() * 60));
    row(
        "Hari ini",
        &if control.shows_today {
            format!("online {online}")
        } else {
            format!("online {online} (privat, tidak dikirim)")
        },
    );
    row(
        "Penonton",
        &match viewers(config) {
            Err(_) => "tidak diketahui, server tidak menjawab".into(),
            Ok(count) if control.shows_viewers => format!("{count} lagi liat"),
            Ok(count) => format!("{count} lagi liat (privat, tidak ditampilkan)"),
        },
    );
    row("Pesan", note.as_deref().unwrap_or("tidak ada"));
    row("Tampil", visible_state(running, control, config));

    Ok(())
}

fn visible_state(running: bool, control: &Control, config: &Config) -> &'static str {
    if !running || control.paused {
        return "offline";
    }

    if Delivery::age().is_none_or(|age| age >= EXPIRES_AFTER) {
        return "offline, kiriman terakhir gagal (cek token dan server)";
    }

    Report::collect(control, config).describe_state()
}

fn row(label: &str, value: &str) {
    println!("{label:<10}{value}");
}

fn server_is_up(config: &Config) -> bool {
    client()
        .get(format!("{}/up", config.server.trim_end_matches('/')))
        .call()
        .is_ok()
}

/// How many tabs follow the page live.
fn viewers(config: &Config) -> Result<usize> {
    #[derive(Deserialize)]
    struct Answer {
        viewers: usize,
    }

    let answer: Answer = client()
        .get(format!("{}/api/viewers", config.server.trim_end_matches('/')))
        .header("accept", "application/json")
        .header("authorization", format!("Bearer {}", config.token))
        .call()?
        .body_mut()
        .read_json()?;

    Ok(answer.viewers)
}

fn client() -> ureq::Agent {
    ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(3)))
        .max_redirects(0)
        .build()
        .into()
}

fn describe_limits(limits: &Limits) -> String {
    let describe_window = |name: &str, window: Window| {
        let left = Duration::try_from(window.resets_at.duration_since(Timestamp::now())).unwrap_or_default();

        format!("{name} {}%, reset {} lagi", window.used_percentage, describe(left))
    };

    [("5 jam", limits.five_hour), ("mingguan", limits.seven_day)]
        .into_iter()
        .filter_map(|(name, window)| Some(describe_window(name, window?)))
        .collect::<Vec<_>>()
        .join(" · ")
}

fn compact(count: u64) -> String {
    match count {
        0..1_000 => count.to_string(),
        1_000..1_000_000 => format!("{} rb", count / 1_000),
        _ => format!("{},{} jt", count / 1_000_000, count / 100_000 % 10),
    }
}

fn describe(duration: Duration) -> String {
    let seconds = duration.as_secs();

    match (seconds / 3600, seconds / 60 % 60) {
        (0, 0) => format!("{seconds} detik"),
        (0, minutes) => format!("{minutes} menit"),
        (hours @ 0..24, minutes) => format!("{hours} jam {minutes} menit"),
        (hours, _) => format!("{} hari {} jam", hours / 24, hours % 24),
    }
}

fn lock_file() -> Result<File> {
    config::private_file()
        .read(true)
        .create(true)
        .open(config::directory()?.join("agent.lock"))
        .context("tidak bisa membuka agent.lock")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn large_counts_are_shortened() {
        assert_eq!(compact(999), "999");
        assert_eq!(compact(342_437), "342 rb");
        assert_eq!(compact(37_358_223), "37,3 jt");
    }

    #[test]
    fn durations_read_naturally() {
        assert_eq!(describe(Duration::from_secs(12)), "12 detik");
        assert_eq!(describe(Duration::from_secs(150)), "2 menit");
        assert_eq!(describe(Duration::from_secs(5400)), "1 jam 30 menit");
        assert_eq!(describe(Duration::from_secs(183_600)), "2 hari 3 jam");
    }
}
