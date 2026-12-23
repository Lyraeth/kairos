use laravel::head;
use laravel::http::StatusCode;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::presence::{CurrentPresence, Presence};

pub async fn show(current: Inject<CurrentPresence>) -> Page {
    head::merge(&current.profile());

    inertia::render(
        "Presence/Show",
        props! { presence => current.get(), now => laravel::now().timestamp(), season => current.season() },
    )
}

pub async fn update(current: Inject<CurrentPresence>, Valid(presence): Valid<Presence>) -> laravel::Result<StatusCode> {
    current.update(presence).await?;

    Ok(StatusCode::NO_CONTENT)
}
