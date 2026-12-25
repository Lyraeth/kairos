use laravel::cookie::Cookie;
use laravel::prelude::*;
use serde_json::{Value, json};

use super::room_presence::sign_in;
use crate::rooms::{Pass, RoomActivity};

/// Gives a member's agent a link that lets their browser in.
pub async fn store(
    activity: Inject<RoomActivity>,
    Params(room): Params<String>,
    request: Request,
) -> laravel::Result<Json<Value>> {
    let member = sign_in(&room, &request).await?;
    let key = activity.issue_entry(&member);

    Ok(Json(json!({ "path": format!("/rooms/{room}/enter/{key}") })))
}

/// Remembers the browser, then leaves the key out of its address bar.
pub async fn show(
    activity: Inject<RoomActivity>,
    Params((room, key)): Params<(String, String)>,
) -> laravel::Result<Redirect> {
    let Some(pass) = activity.enter(&room, &key).await? else {
        return Err(laravel::abort(403));
    };
    let cookie = Cookie::new(Pass::cookie_name(&room), serde_json::to_string(&pass)?).forever();

    Ok(Redirect::to(format!("/rooms/{room}")).with_cookie(cookie))
}
