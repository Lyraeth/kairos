use laravel::http::sse::EventStream;
use laravel::prelude::*;
use serde_json::json;

use crate::presence::CurrentPresence;

#[laravel::query]
pub struct Visit {
    tab: Option<u32>,
}

pub async fn show(current: Inject<CurrentPresence>, Query(visit): Query<Visit>) -> laravel::Result<EventStream> {
    let Some(mut viewer) = current.join(visit.tab) else {
        return Err(laravel::abort(503));
    };

    let events = EventStream::channel(async move |sender| {
        loop {
            let viewers = current.public_viewers();
            sender
                .send(Json(json!({
                    "presence": current.get(),
                    "viewers": viewers,
                    "season": current.season(),
                    "now": laravel::now().timestamp(),
                })))
                .await?;
            viewer.next_change(viewers.is_some()).await;
        }
    });

    // A stream only ends when the server stops, and browsers should then reconnect.
    Ok(events.without_end_event())
}
