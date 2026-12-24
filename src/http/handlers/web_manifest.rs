use laravel::prelude::*;
use serde_json::json;

use crate::presence::{BACKGROUND, CurrentPresence, DESCRIPTION};

/// Lets phones install the page as an app with the owner's name and mascot.
pub async fn show(current: Inject<CurrentPresence>) -> Response {
    let profile = current.profile();
    // The mascot sits in the middle of the icon, so nothing is lost when a phone cuts it into a circle...
    let icons: Vec<_> = [192, 512]
        .into_iter()
        .flat_map(|size| ["any", "maskable"].map(|purpose| (size, purpose)))
        .map(|(size, purpose)| {
            json!({
                "src": profile.mascot.icon(size),
                "sizes": format!("{size}x{size}"),
                "type": "image/png",
                "purpose": purpose,
            })
        })
        .collect();

    Json(json!({
        "id": "/",
        "name": profile.name,
        "short_name": profile.name,
        "description": DESCRIPTION,
        "start_url": "/",
        "scope": "/",
        "display": "standalone",
        "background_color": BACKGROUND,
        "theme_color": BACKGROUND,
        "icons": icons,
    }))
    .with_headers([
        ("content-type", "application/manifest+json"),
        ("cache-control", "no-cache"),
    ])
}
