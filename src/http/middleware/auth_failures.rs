use laravel::http::{Next, middleware};
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};

/// Authentication rejects a bad token before the route's `Throttle` runs, so failures are
/// limited by IP here, before the token is looked up.
#[middleware]
pub async fn throttle_failed_auth(request: Request, next: Next) -> laravel::Result<Response> {
    let key = format!("auth-failures:{}", request.ip());
    let limit = Limit::per_minute(60);
    rate_limit::check(&key, limit).await??;

    let response = next.run(request).await;

    if response.status() == StatusCode::UNAUTHORIZED {
        rate_limit::hit(&key, limit).await?;
    }

    Ok(response)
}
