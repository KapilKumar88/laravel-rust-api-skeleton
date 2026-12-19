use laravel::auth::RequestGuard;
use laravel::container::singleton;
use laravel::prelude::*;

use crate::models::{PersonalAccessToken, User};

/// Authenticates the `Authorization: Bearer` header.
#[singleton]
pub struct ApiTokens;

impl RequestGuard for ApiTokens {
    type User = User;

    async fn user(&self, request: &mut Request) -> laravel::Result<Option<User>> {
        let Some(plain) = request.bearer_token() else {
            return Ok(None);
        };

        let Some(token) = PersonalAccessToken::find_active(plain).await? else {
            return Ok(None);
        };

        User::first_where(User::id.eq(token.user_id)).await
    }
}
