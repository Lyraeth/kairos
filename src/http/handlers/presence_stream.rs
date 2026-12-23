use laravel::http::sse::EventStream;
use laravel::prelude::*;
use serde_json::json;

use crate::presence::CurrentPresence;

pub async fn show(current: Inject<CurrentPresence>) -> laravel::Result<EventStream> {
    let Some(mut viewer) = current.join() else {
        return Err(laravel::abort(503));
    };

    let events = EventStream::channel(async move |sender| {
        loop {
            sender
                .send(Json(json!({
                    "presence": current.get(),
                    "viewers": current.public_viewers(),
                    "season": current.season(),
                    "now": laravel::now().timestamp(),
                })))
                .await?;
            viewer.next_change().await;
        }
    });

    // A stream only ends when the server stops, and browsers should then reconnect.
    Ok(events.without_end_event())
}
