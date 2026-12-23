use laravel::prelude::*;
use serde_json::{Value, json};

use crate::presence::CurrentPresence;

/// Tells the owner how many people are watching, even while the page doesn't.
pub async fn show(current: Inject<CurrentPresence>) -> Json<Value> {
    Json(json!({ "viewers": current.viewers() }))
}
