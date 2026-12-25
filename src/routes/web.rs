use laravel::http::middleware::PreventRequestForgery;
use laravel::prelude::*;
use laravel::session::StartSession;

use crate::http::handlers::{
    badge, presence, presence_stream, preview, room_entries, room_stream, rooms, web_manifest,
};

pub fn routes(route: &mut Router) {
    route.get("/", presence::show);
    route.get("/presence/stream", presence_stream::show);
    // These need no session, and the badge's cookies would only end up at image proxies...
    route
        .get("/badge.svg", badge::show)
        .without_middleware::<StartSession>()
        .without_middleware::<PreventRequestForgery>();
    route
        .get("/site.webmanifest", web_manifest::show)
        .without_middleware::<StartSession>()
        .without_middleware::<PreventRequestForgery>();
    route.get("/rooms", rooms::index);
    route.get("/rooms/{room}", rooms::show);
    route.get("/rooms/{room}/stream", room_stream::show);
    route.get("/rooms/{room}/enter/{key}", room_entries::show);
    route.get("/preview/{scenario}", preview::show);

    route.fallback(async || laravel::abort(404));
}
