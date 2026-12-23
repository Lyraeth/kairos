use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::presence::{Mascot, Presence, Scenario, Season};

#[laravel::query]
pub struct Appearance {
    #[default = Mascot::Cat]
    mascot: Mascot,
    season: Option<Season>,
}

pub async fn show(Params(scenario): Params<Scenario>, Query(appearance): Query<Appearance>) -> laravel::Result<Page> {
    if !laravel::config().app.env.is_local() {
        return Err(laravel::abort(404));
    }

    Ok(inertia::render(
        "Presence/Show",
        props! {
            presence => Presence::sample(scenario, appearance.mascot),
            viewers => 3,
            season => appearance.season,
            now => laravel::now().timestamp(),
            preview => true,
        },
    ))
}
