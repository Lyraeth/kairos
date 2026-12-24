use laravel::prelude::*;

use crate::http::handlers::{panel, presence, viewers};
use crate::http::middleware::authenticate_agent;

pub fn routes(route: &mut Router) {
    route.put("/presence", presence::update).middleware(authenticate_agent);
    route.get("/panel", panel::show).middleware(authenticate_agent);
    route.get("/viewers", viewers::show).middleware(authenticate_agent);
}
