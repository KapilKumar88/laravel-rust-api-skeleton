use laravel::http::{HeaderValue, Next, header, middleware};
use laravel::prelude::*;

/// API clients get JSON errors even when they send no `Accept` header.
#[middleware]
pub async fn force_json(mut request: Request, next: Next) -> Response {
    request
        .headers_mut()
        .insert(header::ACCEPT, HeaderValue::from_static("application/json"));

    next.run(request).await
}
