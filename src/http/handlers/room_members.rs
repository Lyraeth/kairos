use laravel::http::StatusCode;
use laravel::prelude::*;
use serde_json::{Value, json};

use super::room_presence::sign_in;
use crate::presence::Profile;
use crate::rooms::{Room, RoomActivity};

#[laravel::input]
#[validate(anyone)]
pub struct NewMember {
    #[validate(required, max_length(100))]
    code: String,
    profile: Profile,
}

/// Trades an invite code for a token of the new member's own.
pub async fn store(Valid(input): Valid<NewMember>) -> laravel::Result<Json<Value>> {
    let Some(room) = Room::find_by_invite(&input.code).await? else {
        return Err(laravel::abort(404));
    };
    let Some(token) = room.admit(&input.profile).await? else {
        return Err(laravel::abort(409));
    };

    Ok(Json(json!({ "room": room.slug, "name": room.name, "token": token })))
}

pub async fn destroy(
    activity: Inject<RoomActivity>,
    Params(room): Params<String>,
    request: Request,
) -> laravel::Result<StatusCode> {
    let member = sign_in(&room, &request).await?;
    member.room.remove(&member.id).await?;
    activity.forget(&member);

    Ok(StatusCode::NO_CONTENT)
}
