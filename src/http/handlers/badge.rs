use std::collections::HashMap;
use std::sync::LazyLock;

use laravel::prelude::*;
use laravel::view::{Html, View};
use serde::{Deserialize, Serialize};

use crate::presence::{ClaudeActivity, CurrentPresence, Presence, Season, State};

const TEXT_START: usize = 58;
const PADDING: usize = 14;

/// The pixels by season, mascot, and pose, drawn by `scripts/mascot-images.mjs`.
type Drawings = HashMap<String, HashMap<String, HashMap<String, String>>>;

static DRAWINGS: LazyLock<Drawings> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../../../resources/mascots.json")).expect("mascots.json should be valid")
});

#[laravel::query]
pub struct Appearance {
    #[default = Language::En]
    lang: Language,
}

#[derive(Clone, Copy, Deserialize, Serialize, Enum)]
#[serde(rename_all = "lowercase")]
pub enum Language {
    En,
    Id,
}

/// A small image of the current status for a README. It names no project, song, or app, because others keep copies.
pub async fn show(current: Inject<CurrentPresence>, Query(appearance): Query<Appearance>) -> View {
    let presence = current.get();
    let profile = current.profile();
    // Control characters are not allowed in SVG, even when escaped...
    let name: String = profile
        .name
        .chars()
        .filter(|character| !character.is_control())
        .collect();
    let status = status(&presence, appearance.lang);
    let outfit = current.season().map_or("plain", Season::id);
    let mascot = DRAWINGS
        .get(outfit)
        .and_then(|mascots| mascots.get(&profile.mascot.id())?.get(pose(&presence)))
        .cloned()
        .unwrap_or_default();
    let width = TEXT_START + text_width(&name).max(text_width(status)) + PADDING;

    view("badge", data! { name, status, width })
        .with_html("mascot", Html::raw(mascot))
        .with_headers([("content-type", "image/svg+xml"), ("cache-control", "no-store")])
}

fn status(presence: &Presence, language: Language) -> &'static str {
    let is_claude_working = presence
        .claude
        .as_ref()
        .is_some_and(|claude| matches!(claude.activity, ClaudeActivity::Working));

    let (english, indonesian) = match presence.state {
        State::Offline => ("offline", "offline"),
        State::Away => ("away for a bit", "pergi sebentar"),
        State::Online if is_claude_working => ("working with Claude", "kerja bareng Claude"),
        State::Online if presence.coding.is_some() => ("coding", "lagi ngoding"),
        State::Online if presence.music.is_some() => ("listening to music", "lagi dengerin musik"),
        State::Online => ("online", "online"),
    };

    match language {
        Language::En => english,
        Language::Id => indonesian,
    }
}

/// Matches the pose the mascot has on the page.
fn pose(presence: &Presence) -> &'static str {
    match presence.state {
        State::Offline => "sleeping",
        State::Away => "away",
        State::Online if presence.coding.is_some() => "typing",
        State::Online if presence.music.is_some() => "music",
        State::Online => "idle",
    }
}

/// An estimate, since only the browser knows the font. Characters outside ASCII can be twice as wide.
fn text_width(text: &str) -> usize {
    text.chars()
        .map(|character| if character.is_ascii() { 8 } else { 16 })
        .sum()
}
