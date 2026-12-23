mod agent;
mod handle_inertia_requests;
mod local;

use laravel::http::{Next, middleware};
use laravel::prelude::*;

pub use agent::authenticate_agent;
pub use handle_inertia_requests::HandleInertiaRequests;
pub use local::{LOCAL_HOSTS, refuse_public_hosts};

#[middleware]
pub async fn example_middleware(request: Request, next: Next) -> Response {
    next.run(request).await
}
