use laravel::prelude::*;

use crate::http::handlers::{presence, preview};

pub fn routes(route: &mut Router) {
    route.get("/", presence::show);
    route.get("/preview/{scenario}", preview::show);

    route.fallback(async || laravel::abort(404));
}
