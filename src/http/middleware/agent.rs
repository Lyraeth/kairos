use laravel::config::Section;
use laravel::http::{Next, middleware};
use laravel::prelude::*;

use crate::config::services::Agent;

#[middleware]
pub async fn authenticate_agent(agent: Section<Agent>, request: Request, next: Next) -> laravel::Result<Response> {
    let expected = agent.token.as_deref().filter(|token| !token.is_empty());

    if expected.is_none() || request.bearer_token() != expected {
        laravel::abort!(401);
    }

    Ok(next.run(request).await)
}
