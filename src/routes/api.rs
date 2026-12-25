use laravel::http::middleware::Throttle;
use laravel::prelude::*;

use crate::http::handlers::{panel, presence, room_entries, room_members, room_presence, viewers};
use crate::http::middleware::{authenticate_agent, refuse_public_hosts};

pub fn routes(route: &mut Router) {
    route.put("/presence", presence::update).middleware(authenticate_agent);
    route.get("/panel", panel::show).middleware(authenticate_agent);
    route.get("/viewers", viewers::show).middleware(authenticate_agent);

    // Members' agents run on other computers, and each signs in with a token of its own...
    route
        .prefix("/rooms")
        .without_middleware::<refuse_public_hosts>()
        .group(|route| {
            route
                .post("/members", room_members::store)
                .middleware(Throttle::per_minute(20).bucket("room-members"));
            route.delete("/{room}/member", room_members::destroy);
            route.put("/{room}/presence", room_presence::update);
            route.post("/{room}/entries", room_entries::store);
        });
}
