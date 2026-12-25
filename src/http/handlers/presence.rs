use laravel::config::Section;
use laravel::head;
use laravel::http::StatusCode;
use laravel::inertia::{self, props};
use laravel::prelude::*;

use super::rooms;
use crate::config::services::Agent;
use crate::presence::{CurrentPresence, Presence};

pub async fn show(agent: Section<Agent>, current: Inject<CurrentPresence>) -> Response {
    if !agent.has_page() {
        return redirect!(rooms::index).into_response();
    }

    head::merge(&current.profile());

    inertia::render(
        "Presence/Show",
        props! { presence => current.get(), now => laravel::now().timestamp(), season => current.season() },
    )
    .into_response()
}

pub async fn update(current: Inject<CurrentPresence>, Valid(presence): Valid<Presence>) -> laravel::Result<StatusCode> {
    current.update(presence).await?;

    Ok(StatusCode::NO_CONTENT)
}
