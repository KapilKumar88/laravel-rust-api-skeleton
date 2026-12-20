use laravel::auth::Passwords;
use laravel::db;
use laravel::hash::Password;
use laravel::prelude::*;
use serde_json::Value;

use crate::http::responses;
use crate::models::{PersonalAccessToken, User};

#[laravel::input]
#[validate(anyone)]
pub struct NewPassword {
    #[validate(required)]
    token: String,
    #[transform(lowercase)]
    #[validate(required, email, max_length(255))]
    email: String,
    #[validate(required, min_length(8), confirmed)]
    password: Password,
}

pub async fn store(passwords: Passwords<User>, Valid(input): Valid<NewPassword>) -> laravel::Result<Json<Value>> {
    // A new password must never be saved while old API tokens stay valid...
    db::transaction(async |_| {
        let user = passwords.reset(&input.email, &input.token, &input.password).await?;

        PersonalAccessToken::revoke_all(user.id).await
    })
    .await?;

    Ok(responses::message("Password reset successfully."))
}
