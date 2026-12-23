use laravel::prelude::*;

use crate::http::handlers::{presence, presence_stream, preview};

pub fn routes(route: &mut Router) {
    route.get("/", presence::show);
    route.get("/presence/stream", presence_stream::show);
    route.get("/preview/{scenario}", preview::show);

    route.fallback(async || laravel::abort(404));
}
