use laravel::prelude::*;
use serde_json::json;

use crate::http::handlers::{presence, viewers};
use crate::http::middleware::authenticate_agent;

pub fn routes(route: &mut Router) {
    route.get("/version", async || Json(json!({ "laravel": laravel::VERSION })));
    route.put("/presence", presence::update).middleware(authenticate_agent);
    route.get("/viewers", viewers::show).middleware(authenticate_agent);
}
