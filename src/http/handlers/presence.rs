use laravel::http::StatusCode;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::presence::{CurrentPresence, Presence};

pub async fn show(current: Inject<CurrentPresence>) -> Page {
    inertia::render(
        "Presence/Show",
        props! { presence => current.get(), now => laravel::now().timestamp() },
    )
}

pub async fn update(current: Inject<CurrentPresence>, Valid(presence): Valid<Presence>) -> StatusCode {
    current.update(presence);

    StatusCode::NO_CONTENT
}
