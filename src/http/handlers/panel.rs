use laravel::prelude::*;
use serde_json::{Value, json};

use super::badge::{Appearance, drawing, status};
use crate::presence::CurrentPresence;

/// What the agent shows in the owner's desktop panel: the page as visitors see it now, and the count they may not see.
pub async fn show(current: Inject<CurrentPresence>, Query(appearance): Query<Appearance>) -> Json<Value> {
    let presence = current.get();

    Json(json!({
        "name": current.profile().name,
        "status": status(&presence, appearance.lang),
        "mascot": icon(&drawing(&current, &presence)),
        "viewers": current.viewers(),
        "address": laravel::config().app.url,
    }))
}

/// A still image in the page's dark colours, since desktop panels are dark. Every pixel is one unit of the square.
fn icon(drawing: &str) -> String {
    format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="18" height="18" viewBox="0 -3 18 18" shape-rendering="crispEdges"><style>.foreground{{fill:#ededed}}.muted-foreground{{fill:#999}}.card{{fill:#161616}}.primary{{fill:#e58a6b}}.festive{{fill:#f0465a}}.gold{{fill:#f2c14e}}.snow{{fill:#c4c4c4}}.frame-b{{display:none}}</style>{drawing}</svg>"#
    )
}
