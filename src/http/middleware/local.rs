use laravel::http::{Next, middleware};
use laravel::prelude::*;

pub const LOCAL_HOSTS: [&str; 2] = ["localhost", "127.0.0.1"];

/// Hides the owner's API from the public tunnel, since their agent runs on this computer.
#[middleware]
pub async fn refuse_public_hosts(request: Request, next: Next) -> laravel::Result<Response> {
    // The raw header, because a visitor could forge the forwarded host that `request.host()` may use.
    let host = request.header("host").and_then(|host| host.split(':').next());

    if !host.is_some_and(|host| LOCAL_HOSTS.contains(&host)) {
        laravel::abort!(404);
    }

    Ok(next.run(request).await)
}
