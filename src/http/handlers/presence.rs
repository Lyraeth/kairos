use laravel::inertia::{self, Page, props};

use crate::presence::Presence;

pub async fn show() -> Page {
    inertia::render(
        "Presence/Show",
        props! { presence => Presence::offline(), now => laravel::now().timestamp() },
    )
}
