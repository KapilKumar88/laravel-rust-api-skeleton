use laravel::prelude::*;
use serde_json::Value;

use crate::http::responses;
use crate::models::User;

pub async fn show(Authenticated(user): Authenticated<User>) -> Json<Value> {
    responses::data("Profile retrieved successfully.", user)
}
