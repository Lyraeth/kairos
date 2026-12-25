use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard, PoisonError};

use laravel::prelude::*;
use laravel::storage::{self, NotFound};
use laravel::stream::TryStreamExt;
use laravel::time::Timestamp;
use laravel::{str, task};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use tokio::sync::watch;

use crate::presence::{Presence, Profile, Report, State};

const FOLDER: &str = "rooms";
const MAX_MEMBERS: usize = 100;
const MAX_STREAMS: usize = 200;
const MAX_SLUG_LENGTH: usize = 40;
const INVITE_LENGTH: usize = 12;
const ENTRY_LASTS_MINUTES: i64 = 2;

/// A group of people who see each other's status. Only the room and who is in it are saved, never what they do.
///
/// Everyone has their own files, so the console and the running server never overwrite each other's changes.
#[derive(Serialize, Deserialize)]
pub struct Room {
    pub slug: String,
    pub name: String,
    invite: Hash,
    /// Opens the room on a shared screen that has no member of its own.
    screen: Option<Hash>,
}

pub struct Member {
    pub id: String,
    pub profile: Profile,
}

/// What a member's agent signs in with. Only its hash is saved.
#[derive(Serialize, Deserialize)]
struct Credential {
    secret: Hash,
}

/// The SHA-256 of a random secret, which needs no slow password hash.
#[derive(Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
struct Hash(String);

impl Hash {
    fn of(secret: &str) -> Self {
        Self(
            Sha256::digest(secret)
                .iter()
                .map(|byte| format!("{byte:02x}"))
                .collect(),
        )
    }
}

impl Room {
    /// Returns the room with its invite code, or `None` when the name is taken.
    pub async fn create(name: &str) -> laravel::Result<Option<(Self, String)>> {
        let slug: String = name.ascii().slug().chars().take(MAX_SLUG_LENGTH).collect();
        if !is_slug(&slug) {
            return Err(laravel::abort_with(422, "The name needs at least one letter or digit."));
        }
        if Self::find(&slug).await?.is_some() {
            return Ok(None);
        }

        let mut room = Self {
            slug,
            name: name.trim().to_owned(),
            invite: Hash::of(""),
            screen: None,
        };
        let code = room.renew_invite().await?;

        Ok(Some((room, code)))
    }

    pub async fn all() -> laravel::Result<Vec<Self>> {
        let folders: Vec<String> = storage::directories(FOLDER)?.try_collect().await?;
        let mut rooms = Vec::new();
        for folder in folders {
            let slug = folder.rsplit('/').next().unwrap_or_default();
            rooms.extend(Self::find(slug).await?);
        }
        rooms.sort_by(|one, other| one.slug.cmp(&other.slug));

        Ok(rooms)
    }

    pub async fn find(slug: &str) -> laravel::Result<Option<Self>> {
        if !is_slug(slug) {
            return Ok(None);
        }

        read(&format!("{FOLDER}/{slug}/room.json")).await
    }

    pub async fn find_by_invite(code: &str) -> laravel::Result<Option<Self>> {
        let code = code.trim().to_lowercase();
        let Some((slug, _)) = code.rsplit_once('-') else {
            return Ok(None);
        };

        Ok(Self::find(slug).await?.filter(|room| room.invite == Hash::of(&code)))
    }

    /// Replaces the invite code, so the old one stops working. Members stay.
    pub async fn renew_invite(&mut self) -> laravel::Result<String> {
        let code = format!("{}-{}", self.slug, str::random(INVITE_LENGTH).to_lowercase());
        self.invite = Hash::of(&code);
        self.save().await?;

        Ok(code)
    }

    /// Replaces the link for a shared screen, and closes screens that used the old one.
    pub async fn renew_screen(&mut self) -> laravel::Result<String> {
        let key = str::random(40);
        self.screen = Some(Hash::of(&key));
        self.save().await?;

        Ok(key)
    }

    pub async fn remove_screen(&mut self) -> laravel::Result<()> {
        self.screen = None;

        self.save().await
    }

    pub async fn delete(self) -> laravel::Result<()> {
        storage::delete_directory(&self.folder()).await
    }

    pub async fn members(&self) -> laravel::Result<Vec<Member>> {
        let mut members = Vec::new();
        for id in self.member_ids().await? {
            // Someone may leave while the others are read...
            if let Some(profile) = read(&self.profile_path(&id)).await? {
                members.push(Member { id, profile });
            }
        }

        Ok(members)
    }

    /// Returns the new member's token, or `None` when the room is full.
    pub async fn admit(&self, profile: &Profile) -> laravel::Result<Option<String>> {
        if self.member_ids().await?.len() >= MAX_MEMBERS {
            return Ok(None);
        }

        let (id, secret) = (str::random(16), str::random(40));
        let credential = Credential {
            secret: Hash::of(&secret),
        };
        self.save_profile(&id, profile).await?;
        storage::put(&self.member_path(&id), serde_json::to_vec(&credential)?).await?;

        Ok(Some(format!("{id}.{secret}")))
    }

    pub async fn has_member(&self, id: &str) -> laravel::Result<bool> {
        Ok(is_id(id) && storage::exists(&self.member_path(id)).await?)
    }

    /// Takes away their access, both to send and to look.
    pub async fn remove(&self, id: &str) -> laravel::Result<()> {
        storage::delete(&self.member_path(id)).await?;

        storage::delete(&self.profile_path(id)).await
    }

    async fn member_ids(&self) -> laravel::Result<Vec<String>> {
        let files: Vec<String> = storage::files(&format!("{}/members", self.folder()))?
            .try_collect()
            .await?;

        Ok(files
            .iter()
            .filter_map(|file| file.rsplit('/').next()?.strip_suffix(".json"))
            .map(Into::into)
            .collect())
    }

    async fn save(&self) -> laravel::Result<()> {
        storage::put(&format!("{}/room.json", self.folder()), serde_json::to_vec(self)?).await
    }

    /// Kept apart from the credential, or saving a new name could let someone back in who was just removed.
    async fn save_profile(&self, id: &str, profile: &Profile) -> laravel::Result<()> {
        storage::put(&self.profile_path(id), serde_json::to_vec(profile)?).await
    }

    fn folder(&self) -> String {
        format!("{FOLDER}/{}", self.slug)
    }

    fn member_path(&self, id: &str) -> String {
        format!("{}/members/{id}.json", self.folder())
    }

    fn profile_path(&self, id: &str) -> String {
        format!("{}/profiles/{id}.json", self.folder())
    }
}

/// Someone's agent that proved with its token to be in the room.
pub struct SignedIn {
    pub room: Room,
    pub id: String,
}

impl SignedIn {
    pub async fn from_token(slug: &str, token: Option<&str>) -> laravel::Result<Option<Self>> {
        let Some((id, secret)) = token.and_then(|token| token.split_once('.')) else {
            return Ok(None);
        };
        let Some(room) = Room::find(slug).await?.filter(|_| is_id(id)) else {
            return Ok(None);
        };
        let credential: Option<Credential> = read(&room.member_path(id)).await?;

        Ok(credential
            .is_some_and(|credential| credential.secret == Hash::of(secret))
            .then(|| Self { room, id: id.into() }))
    }
}

/// Why a browser may see a room, kept in an encrypted cookie. It is checked again for everything the browser gets.
#[derive(Clone, Serialize, Deserialize)]
pub enum Pass {
    Member(String),
    Screen(Key),
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Key(Hash);

impl Pass {
    pub fn cookie_name(slug: &str) -> String {
        format!("kairos_room_{slug}")
    }

    /// The room, unless this pass was taken away in the meantime.
    pub async fn open(&self, slug: &str) -> laravel::Result<Option<Room>> {
        let Some(room) = Room::find(slug).await? else {
            return Ok(None);
        };
        let is_valid = match self {
            Self::Member(id) => room.has_member(id).await?,
            Self::Screen(Key(hash)) => room.screen.as_ref() == Some(hash),
        };

        Ok(is_valid.then_some(room))
    }
}

/// What everyone in every room is doing, kept in memory only like the owner's own presence.
#[derive(Default)]
pub struct RoomActivity {
    rooms: Mutex<HashMap<String, Live>>,
    entries: Mutex<HashMap<Hash, Entry>>,
}

#[derive(Default)]
struct Live {
    reports: HashMap<String, Report>,
    changes: watch::Sender<()>,
}

/// A link that lets a member's browser in once.
struct Entry {
    slug: String,
    member: String,
    expires_at: Timestamp,
}

#[derive(Serialize)]
pub struct MemberPresence {
    id: String,
    presence: Presence,
}

/// Someone following a room live.
pub struct RoomViewer(watch::Receiver<()>);

impl RoomViewer {
    /// Waits for the next report, or ten seconds so expired ones are noticed too.
    pub async fn next_change(&mut self) {
        // Many people report on their own schedule, so their changes are sent together...
        task::sleep(1.seconds()).await;
        let _ = task::timeout(10.seconds(), self.0.changed()).await;
    }
}

impl RoomActivity {
    pub async fn update(&self, member: &SignedIn, mut presence: Presence) -> laravel::Result<()> {
        if let Some(profile) = presence.profile.take() {
            let saved: Option<Profile> = read(&member.room.profile_path(&member.id)).await?;
            if saved.as_ref() != Some(&profile) {
                member.room.save_profile(&member.id, &profile).await?;
            }
        }

        let mut rooms = lock(&self.rooms);
        let live = rooms.entry(member.room.slug.clone()).or_default();
        live.reports.insert(member.id.clone(), Report::new(presence.for_room()));
        live.changes.send_replace(());

        Ok(())
    }

    pub fn forget(&self, member: &SignedIn) {
        if let Some(live) = lock(&self.rooms).get_mut(&member.room.slug) {
            live.reports.remove(&member.id);
            live.changes.send_replace(());
        }
    }

    pub async fn members(&self, room: &Room) -> laravel::Result<Vec<MemberPresence>> {
        let members = room.members().await?;
        let mut rooms = lock(&self.rooms);
        let live = rooms.entry(room.slug.clone()).or_default();
        live.reports
            .retain(|id, report| !report.is_over() && members.iter().any(|member| member.id == *id));

        Ok(members
            .into_iter()
            .map(|Member { id, profile }| {
                let presence = live.reports.get(&id).map_or_else(Presence::offline, Report::presence);

                MemberPresence {
                    id,
                    presence: Presence {
                        profile: Some(profile),
                        ..presence
                    },
                }
            })
            .collect())
    }

    /// How many members are online, and how many there are.
    pub async fn count(&self, room: &Room) -> laravel::Result<(usize, usize)> {
        let members = self.members(room).await?;
        let online = members
            .iter()
            .filter(|member| matches!(member.presence.state, State::Online));

        Ok((online.count(), members.len()))
    }

    /// Returns `None` while too many browsers follow the room.
    pub fn follow(&self, room: &Room) -> Option<RoomViewer> {
        let mut rooms = lock(&self.rooms);
        let live = rooms.entry(room.slug.clone()).or_default();

        (live.changes.receiver_count() < MAX_STREAMS).then(|| RoomViewer(live.changes.subscribe()))
    }

    /// The key of a link that lets a member's browser in once.
    pub fn issue_entry(&self, member: &SignedIn) -> String {
        let key = str::random(40);
        let mut entries = lock(&self.entries);
        entries.retain(|_, entry| !entry.expires_at.is_past());
        entries.insert(
            Hash::of(&key),
            Entry {
                slug: member.room.slug.clone(),
                member: member.id.clone(),
                expires_at: laravel::now().timestamp().plus(ENTRY_LASTS_MINUTES.minutes()),
            },
        );

        key
    }

    /// Trades the key in a link for a pass. A shared screen's key works until it is replaced.
    pub async fn enter(&self, slug: &str, key: &str) -> laravel::Result<Option<Pass>> {
        let hash = Hash::of(key);
        let entry = lock(&self.entries).remove(&hash);
        let pass = match entry {
            Some(entry) if entry.slug == slug && !entry.expires_at.is_past() => Pass::Member(entry.member),
            Some(_) => return Ok(None),
            None => Pass::Screen(Key(hash)),
        };

        Ok(pass.open(slug).await?.map(|_| pass))
    }
}

/// Keeps the slug safe to use in a path and in a cookie's name.
fn is_slug(slug: &str) -> bool {
    !slug.is_empty()
        && slug.len() <= MAX_SLUG_LENGTH
        && slug
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
}

fn is_id(id: &str) -> bool {
    !id.is_empty() && id.bytes().all(|byte| byte.is_ascii_alphanumeric())
}

async fn read<T: DeserializeOwned>(path: &str) -> laravel::Result<Option<T>> {
    match storage::json(path).await {
        Ok(contents) => Ok(Some(contents)),
        Err(error) if error.is::<NotFound>() => Ok(None),
        Err(error) => Err(error),
    }
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}
