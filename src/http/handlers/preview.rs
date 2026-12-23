use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::presence::{Presence, Scenario};

pub async fn show(Params(scenario): Params<Scenario>) -> laravel::Result<Page> {
    if !laravel::config().app.env.is_local() {
        return Err(laravel::abort(404));
    }

    Ok(inertia::render(
        "Presence/Show",
        props! {
            presence => Presence::sample(scenario),
            now => laravel::now().timestamp(),
            preview => true,
        },
    ))
}
