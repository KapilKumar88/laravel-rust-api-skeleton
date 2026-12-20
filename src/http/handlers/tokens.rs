use laravel::hash::{self, Password};
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::validation::ValidRequest;
use serde_json::json;

use crate::http::responses;
use crate::models::{PersonalAccessToken, User};

#[laravel::input]
#[validate(anyone)]
pub struct Credentials {
    #[transform(lowercase)]
    #[validate(required, email, max_length(255))]
    email: String,
    #[validate(required)]
    password: Password,
}

/// Log in: issue a new token.
pub async fn store(input: ValidRequest<Credentials>) -> laravel::Result<Response> {
    let key = format!("login:{}|{}", input.email, input.request().ip());
    rate_limit::attempt(&key, Limit::per_minute(5)).await??;

    let user = User::first_where(User::email.eq(input.email.clone())).await?;

    let authenticated = match &user {
        Some(user) => hash::check(&input.password, &user.password).await,
        None => {
            // Take as long as a wrong password would, so timing doesn't reveal accounts...
            hash::make(&input.password).await?;
            false
        }
    };

    let Some(user) = user.filter(|_| authenticated) else {
        let body = responses::failure("Invalid credentials.");

        return Ok((StatusCode::UNAUTHORIZED, body).into_response());
    };

    rate_limit::clear(&key).await?;
    let token = PersonalAccessToken::issue(user.id).await?;

    Ok(responses::data("Logged in successfully.", json!({ "token": token })).into_response())
}

/// Log out: revoke the token used for this request.
pub async fn destroy(request: Request) -> laravel::Result<Response> {
    if let Some(token) = request.bearer_token() {
        PersonalAccessToken::revoke(token).await?;
    }

    Ok(responses::message("Logged out successfully.").into_response())
}
