use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::tz::TimeZone;

use crate::presence::Season;
use crate::rooms::{Pass, Room, RoomActivity};

pub async fn show(
    activity: Inject<RoomActivity>,
    Params(room): Params<String>,
    request: Request,
) -> laravel::Result<Page> {
    let (_, room) = open(&room, &request).await?;

    Ok(inertia::render(
        "Rooms/Show",
        props! {
            room => serde_json::json!({ "slug": room.slug, "name": room.name }),
            members => activity.members(&room).await?,
            season => season(),
            now => laravel::now().timestamp(),
        },
    ))
}

/// Answers the same for a browser without access and a room that doesn't exist.
pub async fn open(slug: &str, request: &Request) -> laravel::Result<(Pass, Room)> {
    let pass: Option<Pass> = request
        .cookie(&Pass::cookie_name(slug))
        .and_then(|cookie| serde_json::from_str(&cookie).ok());
    if let Some(pass) = pass
        && let Some(room) = pass.open(slug).await?
    {
        return Ok((pass, room));
    }

    Err(laravel::abort(403))
}

pub fn season() -> Option<Season> {
    Season::on(laravel::now().with_time_zone(TimeZone::system()).date())
}
