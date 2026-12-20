use laravel::auth::{Passwords, ResetPasswordEmail};
use laravel::mail;
use laravel::prelude::*;
use laravel::task;
use laravel::validation::Validate;
use serde_json::Value;
use url::Url;

use crate::config::auth::PasswordResetSettings;
use crate::http::responses;
use crate::models::User;

#[laravel::query]
pub struct ResetLinkQuery {
    #[default]
    #[transform(lowercase)]
    email: String,
}

/// Query strings drop values that fail their rules, so these are checked separately to answer 422.
#[derive(Validate)]
struct ResetLinkRequest {
    #[validate(required, email, max_length(255))]
    email: String,
}

pub async fn store(
    passwords: Passwords<User>,
    Query(ResetLinkQuery { email }): Query<ResetLinkQuery>,
) -> laravel::Result<Json<Value>> {
    let input = ResetLinkRequest { email };
    input.validate().await?;

    // Looking up the account outside the request keeps the response time the same for any email.
    task::background(async move { send(passwords, input.email).await })?;

    Ok(responses::message(
        "If an account exists for that email, a password reset link has been sent.",
    ))
}

async fn send(passwords: Passwords<User>, email: String) -> laravel::Result<()> {
    passwords
        .send_reset_link_with(&email, async |user, token| {
            let url = reset_url(&email, &token)?;

            // Sent here rather than queued, which would write the plain token to the database...
            mail::to((user.email.as_str(), user.name.as_str()))
                .send(ResetPasswordEmail { url, token })
                .await?;

            Ok(())
        })
        .await
}

fn reset_url(email: &str, token: &str) -> laravel::Result<String> {
    let config = laravel::config();
    let settings = config.section::<PasswordResetSettings>();
    let base = settings.frontend_url.trim_end_matches('/');
    let mut url = Url::parse(&format!("{base}/reset-password/{token}"))?;
    url.query_pairs_mut().append_pair("email", email);

    Ok(url.into())
}
