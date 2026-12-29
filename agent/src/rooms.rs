use std::collections::HashMap;
use std::fs;
use std::io::ErrorKind;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use anyhow::{Context, Result, anyhow, bail, ensure};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::config;
use crate::control::Control;
use crate::language::tr;
use crate::report::Report;
use crate::status::RunningAgent;

const SEND_TIMEOUT: Duration = Duration::from_secs(5);
const HEARTBEAT_EVERY: Duration = Duration::from_secs(30);

/// A server that is down would otherwise hold up the owner's own page on every check.
const RETRY_AFTER: Duration = Duration::from_secs(30);

/// A room this computer sends to, and the token only its server knows.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Membership {
    server: String,
    room: String,
    name: String,
    token: String,
}

impl Membership {
    pub fn all() -> Result<Vec<Self>> {
        match fs::read(path()?) {
            Ok(contents) => serde_json::from_slice(&contents)
                .with_context(|| tr!("rooms.json is not valid", "rooms.json tidak valid")),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(Vec::new()),
            Err(error) => Err(error).with_context(|| tr!("could not read rooms.json", "tidak bisa membaca rooms.json")),
        }
    }

    /// Finds one by its short name, its address, or without either when there is only one.
    fn find(wanted: Option<&str>) -> Result<Self> {
        let mut found = Self::all()?;
        if let Some(wanted) = wanted {
            found.retain(|membership| membership.room == wanted || membership.address() == wanted);
        }

        match found.len() {
            0 => bail!(tr!(
                "you are not in that room, check `kairos room list`",
                "kamu tidak ada di room itu, cek `kairos room list`"
            )),
            1 => Ok(found.remove(0)),
            _ => bail!(tr!(
                "that could be several rooms, use the address from `kairos room list`",
                "ada beberapa room yang cocok, pakai alamat dari `kairos room list`"
            )),
        }
    }

    pub fn address(&self) -> String {
        format!("{}/rooms/{}", self.server, self.room)
    }

    fn send(&self, report: &Report) -> Result<()> {
        client()
            .put(format!("{}/presence", self.api()))
            .header("accept", "application/json")
            .header("authorization", self.authorization())
            .send_json(report)
            .map_err(|error| self.explain(error))?;

        Ok(())
    }

    fn api(&self) -> String {
        format!("{}/api/rooms/{}", self.server, self.room)
    }

    fn authorization(&self) -> String {
        format!("Bearer {}", self.token)
    }

    fn explain(&self, error: ureq::Error) -> anyhow::Error {
        if is_refusal(&error) {
            return anyhow!(tr!(
                "the room no longer accepts you, run `kairos leave {}` to stop trying",
                "room ini tidak lagi menerima kamu, jalankan `kairos leave {}` supaya berhenti mencoba";
                self.room
            ));
        }

        error.into()
    }
}

/// Sends what members may see to every room, while the agent runs.
#[derive(Default)]
pub struct Rooms {
    deliveries: HashMap<String, Delivery>,
}

#[derive(Default)]
struct Delivery {
    accepted: Option<(Report, Instant)>,
    failed_at: Option<Instant>,
}

impl Rooms {
    /// Reads the rooms again every time, so joining and leaving need no restart. Returns whether one got the report.
    pub fn send(&mut self, report: &Report, names_projects: bool) -> bool {
        let memberships = match Membership::all() {
            Ok(memberships) => memberships,
            Err(error) => {
                eprintln!("{error:#}");
                return false;
            }
        };
        self.deliveries
            .retain(|token, _| memberships.iter().any(|membership| membership.token == *token));
        let report = report.for_rooms(names_projects);
        let mut is_delivered = false;

        for membership in memberships {
            let delivery = self.deliveries.entry(membership.token.clone()).or_default();
            if !delivery.is_due(&report) {
                continue;
            }

            match membership.send(&report) {
                Ok(()) => {
                    if delivery.failed_at.is_some() {
                        eprintln!(
                            "{}",
                            tr!("Connected to {} again.", "Terhubung lagi ke {}."; membership.name)
                        );
                    }
                    delivery.failed_at = None;
                    delivery.accepted = Some((report.clone(), Instant::now()));
                    is_delivered = true;
                }
                Err(error) => {
                    if delivery.failed_at.is_none() {
                        eprintln!(
                            "{}",
                            tr!("Could not send to {}: {error:#}", "Gagal mengirim ke {}: {error:#}"; membership.name)
                        );
                    }
                    delivery.failed_at = Some(Instant::now());
                }
            }
        }

        is_delivered
    }

    /// Tells the rooms that heard from this computer that it stops, once and without retrying.
    pub fn say_goodbye(&self) {
        for membership in Membership::all().unwrap_or_default() {
            let is_shown = self
                .deliveries
                .get(&membership.token)
                .is_some_and(|delivery| delivery.failed_at.is_none());
            if is_shown {
                let _ = membership.send(&Report::offline());
            }
        }
    }
}

impl Delivery {
    fn is_due(&self, report: &Report) -> bool {
        if self.failed_at.is_some_and(|at| at.elapsed() < RETRY_AFTER) {
            return false;
        }

        self.accepted
            .as_ref()
            .is_none_or(|(last, at)| last != report || (!report.is_offline() && at.elapsed() >= HEARTBEAT_EVERY))
    }
}

pub fn join(server: &str, code: &str) -> Result<()> {
    let server = server_address(server)?;
    let slug = code.trim().rsplit_once('-').map(|(slug, _)| slug.to_lowercase());
    let mut memberships = Membership::all()?;
    let already = memberships
        .iter()
        .find(|membership| membership.server == server && Some(&membership.room) == slug.as_ref());
    if let Some(membership) = already {
        bail!(tr!(
            "you are already in {}. To join again, run `kairos leave {}` first",
            "kamu sudah ada di {}. Kalau mau gabung ulang, jalankan `kairos leave {}` dulu";
            membership.name,
            membership.room
        ));
    }

    let profile = Control::load()?.profile.unwrap_or_default();
    let mut answer = client()
        .post(format!("{server}/api/rooms/members"))
        .header("accept", "application/json")
        .send_json(json!({ "code": code, "profile": profile }))
        .map_err(|error| match error {
            ureq::Error::StatusCode(404) => anyhow!(tr!(
                "the server doesn't know this code, ask for a new one",
                "server tidak mengenali kode ini, minta kode baru"
            )),
            ureq::Error::StatusCode(409) => anyhow!(tr!("the room is full", "room ini sudah penuh")),
            ureq::Error::StatusCode(429) => anyhow!(tr!(
                "too many attempts, try again in a minute",
                "terlalu banyak percobaan, coba lagi sebentar lagi"
            )),
            error => anyhow!(error).context(tr!("could not join", "tidak bisa gabung")),
        })?;
    let answer: Value = answer.body_mut().read_json()?;
    let text = |key: &str| {
        answer[key].as_str().map(String::from).with_context(|| {
            tr!(
                "the server gave an unexpected answer",
                "server memberi jawaban yang tidak dikenal"
            )
        })
    };
    let membership = Membership {
        room: text("room")?,
        name: text("name")?,
        token: text("token")?,
        server,
    };

    memberships.push(membership.clone());
    save(&memberships)?;

    println!("{}", tr!("You joined {}.", "Kamu gabung ke {}."; membership.name));
    println!(
        "{}",
        tr!(
            "Its members see your name, mascot, status message, music, app, and whether you code or work with an AI, but no AI limits, tokens, or time online. Project names stay private unless you run `kairos project rooms on`. Check it with `kairos preview --room`.",
            "Anggotanya melihat nama, mascot, pesan status, musik, aplikasi, dan apakah kamu lagi ngoding atau kerja bareng AI, tapi tidak melihat limit AI, token, atau total waktu online. Nama project tetap privat kecuali kamu jalankan `kairos project rooms on`. Cek dengan `kairos preview --room`."
        )
    );
    println!(
        "{}",
        tr!("See the room with `kairos room open {}`.", "Lihat room-nya dengan `kairos room open {}`."; membership.room)
    );
    if !RunningAgent::exists()? {
        println!(
            "{}",
            tr!(
                "The agent is not running, so start it with `kairos start`.",
                "Agent belum jalan, nyalakan dengan `kairos start`."
            )
        );
    }

    Ok(())
}

/// Stops sending first, so that works even when the server is gone.
pub fn leave(room: &str) -> Result<()> {
    let membership = Membership::find(Some(room))?;
    let mut memberships = Membership::all()?;
    memberships.retain(|other| *other != membership);
    save(&memberships)?;

    let answer = client()
        .delete(format!("{}/member", membership.api()))
        .header("accept", "application/json")
        .header("authorization", membership.authorization())
        .call();

    match answer {
        Err(error) if !is_refusal(&error) => println!(
            "{}",
            tr!(
                "Nothing is sent to {} anymore, but its server could not be reached. Ask its owner to remove you, or your name stays in the list.",
                "Tidak ada lagi yang dikirim ke {}, tapi servernya tidak bisa dihubungi. Minta pemiliknya mengeluarkan kamu, kalau tidak namamu tetap ada di daftar.";
                membership.name
            )
        ),
        _ => println!("{}", tr!("You left {}.", "Kamu keluar dari {}."; membership.name)),
    }

    Ok(())
}

pub fn list() -> Result<()> {
    for membership in Membership::all()? {
        println!("{:<20}{}", membership.name, membership.address());
    }

    Ok(())
}

pub fn open(room: Option<&str>) -> Result<()> {
    let membership = Membership::find(room)?;
    let mut answer = client()
        .post(format!("{}/entries", membership.api()))
        .header("accept", "application/json")
        .header("authorization", membership.authorization())
        .send_empty()
        .map_err(|error| membership.explain(error))?;
    let answer: Value = answer.body_mut().read_json()?;
    let path = answer["path"].as_str().with_context(|| {
        tr!(
            "the server gave an unexpected answer",
            "server memberi jawaban yang tidak dikenal"
        )
    })?;

    println!("{}", tr!("Open {}{path}", "Buka {}{path}"; membership.server));
    println!(
        "{}",
        tr!(
            "The link is yours alone and works once, within 2 minutes. Your browser stays signed in after that.",
            "Link ini khusus kamu dan berlaku sekali, dalam 2 menit. Setelah itu browsermu tetap masuk."
        )
    );

    Ok(())
}

fn server_address(input: &str) -> Result<String> {
    let input = input.trim().trim_end_matches('/');
    let address = if input.contains("://") {
        input.to_owned()
    } else {
        format!("https://{input}")
    };
    let is_valid = address.split_once("://").is_some_and(|(scheme, host)| {
        ["http", "https"].contains(&scheme) && !host.is_empty() && !host.contains('/') && !host.ends_with(':')
    });
    ensure!(
        is_valid,
        tr!(
            "invalid address, write it like https://rooms.example.com",
            "alamat tidak valid, tulis seperti https://rooms.example.com"
        )
    );

    Ok(address)
}

fn is_refusal(error: &ureq::Error) -> bool {
    matches!(error, ureq::Error::StatusCode(401))
}

fn client() -> ureq::Agent {
    ureq::Agent::config_builder()
        .timeout_global(Some(SEND_TIMEOUT))
        .max_redirects(0)
        .build()
        .into()
}

fn save(memberships: &[Membership]) -> Result<()> {
    let path = path()?;
    let draft = path.with_extension("tmp");
    config::write_private(&draft, &serde_json::to_vec_pretty(memberships)?)?;
    fs::rename(draft, path)?;

    Ok(())
}

fn path() -> Result<PathBuf> {
    Ok(config::directory()?.join("rooms.json"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn addresses_are_completed_and_checked() {
        assert_eq!(
            server_address("rooms.example.com/").unwrap(),
            "https://rooms.example.com"
        );
        assert_eq!(
            server_address("http://localhost:8001").unwrap(),
            "http://localhost:8001"
        );

        for invalid in ["", "https://", "ftp://example.com", "https://example.com/rooms/kantor"] {
            assert!(server_address(invalid).is_err(), "{invalid} should be invalid");
        }
    }

    #[test]
    fn a_failing_room_is_left_alone_for_a_while() {
        let mut delivery = Delivery::default();
        assert!(delivery.is_due(&Report::offline()));

        delivery.failed_at = Some(Instant::now());
        assert!(!delivery.is_due(&Report::offline()));
    }

    #[test]
    fn a_room_hears_the_same_offline_report_once() {
        let delivery = Delivery {
            accepted: Some((Report::offline(), Instant::now())),
            failed_at: None,
        };

        assert!(!delivery.is_due(&Report::offline()));
    }
}
