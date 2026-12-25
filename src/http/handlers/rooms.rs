use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::tz::TimeZone;
use serde_json::json;

use crate::presence::Season;
use crate::rooms::{Pass, Room, RoomActivity};

/// Lists only the rooms this browser may open, so nobody learns about the others.
pub async fn index(activity: Inject<RoomActivity>, request: Request) -> laravel::Result<Page> {
    let mut rooms = Vec::new();
    for room in Room::all().await? {
        if let Some(pass) = pass(&room.slug, &request)
            && pass.open(&room.slug).await?.is_some()
        {
            let (online, total) = activity.count(&room).await?;
            rooms.push(json!({ "slug": room.slug, "name": room.name, "online": online, "total": total }));
        }
    }

    Ok(inertia::render("Rooms/Index", props! { rooms }))
}

pub async fn show(
    activity: Inject<RoomActivity>,
    Params(room): Params<String>,
    request: Request,
) -> laravel::Result<Page> {
    let (_, room) = open(&room, &request).await?;

    Ok(inertia::render(
        "Rooms/Show",
        props! {
            room => json!({ "slug": room.slug, "name": room.name }),
            members => activity.members(&room).await?,
            season => season(),
            now => laravel::now().timestamp(),
        },
    ))
}

/// Answers the same for a browser without access and a room that doesn't exist.
pub async fn open(slug: &str, request: &Request) -> laravel::Result<(Pass, Room)> {
    if let Some(pass) = pass(slug, request)
        && let Some(room) = pass.open(slug).await?
    {
        return Ok((pass, room));
    }

    Err(laravel::abort(403))
}

fn pass(slug: &str, request: &Request) -> Option<Pass> {
    let cookie = request.cookie(&Pass::cookie_name(slug))?;

    serde_json::from_str(&cookie).ok()
}

pub fn season() -> Option<Season> {
    Season::on(laravel::now().with_time_zone(TimeZone::system()).date())
}
