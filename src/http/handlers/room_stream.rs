use laravel::http::sse::EventStream;
use laravel::prelude::*;
use serde_json::json;

use super::rooms;
use crate::rooms::RoomActivity;

pub async fn show(
    activity: Inject<RoomActivity>,
    Params(slug): Params<String>,
    request: Request,
) -> laravel::Result<EventStream> {
    let (pass, room) = rooms::open(&slug, &request).await?;
    let Some(mut viewer) = activity.follow(&room) else {
        return Err(laravel::abort(503));
    };

    let events = EventStream::channel(async move |sender| {
        // Ends as soon as the member is removed or the screen's link is replaced...
        while let Some(room) = pass.open(&slug).await? {
            sender
                .send(Json(json!({
                    "members": activity.members(&room).await?,
                    "season": rooms::season(),
                    "now": laravel::now().timestamp(),
                })))
                .await?;
            viewer.next_change().await;
        }

        Ok(())
    });

    Ok(events.without_end_event())
}
