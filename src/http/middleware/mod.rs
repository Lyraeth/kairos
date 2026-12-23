mod agent;
mod handle_inertia_requests;
mod local;

pub use agent::authenticate_agent;
pub use handle_inertia_requests::HandleInertiaRequests;
pub use local::{LOCAL_HOSTS, refuse_public_hosts};
