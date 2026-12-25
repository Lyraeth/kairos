use laravel::http::StatusCode;
use laravel::prelude::*;
use laravel::validation::ValidRequest;

use crate::presence::Presence;
use crate::rooms::{RoomActivity, SignedIn};

pub async fn update(
    activity: Inject<RoomActivity>,
    Params(room): Params<String>,
    input: ValidRequest<Presence>,
) -> laravel::Result<StatusCode> {
    let (presence, request) = input.into_parts();
    let member = sign_in(&room, &request).await?;
    activity.update(&member, presence).await?;

    Ok(StatusCode::NO_CONTENT)
}

/// Answers the same for a wrong token and a room that doesn't exist.
pub async fn sign_in(room: &str, request: &Request) -> laravel::Result<SignedIn> {
    SignedIn::from_token(room, request.bearer_token())
        .await?
        .ok_or_else(|| laravel::abort(401))
}
