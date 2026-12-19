use laravel::hash::Password;
use laravel::model::create;
use laravel::prelude::*;
use serde_json::Value;

use crate::http::responses;
use crate::models::User;

#[laravel::input]
#[validate(anyone)]
pub struct Registration {
    #[validate(required, max_length(255), alpha_dash)]
    name: String,
    #[transform(lowercase)]
    #[validate(required, email, max_length(255), unique(User::email))]
    email: String,
    #[validate(required, min_length(8))]
    password: Password,
}

pub async fn store(Valid(input): Valid<Registration>) -> laravel::Result<(StatusCode, Json<Value>)> {
    let user = create!(User {
        name: &input.name,
        email: &input.email,
        password: &input.password,
    })
    .await?;

    Ok((
        StatusCode::CREATED,
        responses::data("User registered successfully.", user),
    ))
}
