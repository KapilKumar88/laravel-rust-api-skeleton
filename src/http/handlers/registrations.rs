use hickory_resolver::TokioResolver;
use hickory_resolver::proto::rr::RData;
use laravel::config::app::Environment;
use laravel::db;
use laravel::hash::Password;
use laravel::model::create;
use laravel::prelude::*;
use laravel::validation::{Field, RuleError, ValidationRule, invalid};
use serde_json::Value;

use crate::http::responses;
use crate::models::User;

#[laravel::input]
#[validate(anyone)]
pub struct Registration {
    #[validate(required, max_length(255), alpha_dash)]
    name: String,
    #[transform(lowercase)]
    #[validate(bail, required, email, max_length(255), MailableDomain, unique(User::email))]
    email: String,
    #[validate(required, min_length(8))]
    password: Password,
}

pub async fn store(Valid(input): Valid<Registration>) -> laravel::Result<(StatusCode, Json<Value>)> {
    let created = create!(User {
        name: &input.name,
        email: &input.email,
        password: &input.password,
    })
    .await;

    // A concurrent registration can take the email after the `unique` rule has passed...
    let user = match created {
        Err(error) if db::is_unique_violation(&error) => invalid!(email => "The email has already been taken."),
        created => created?,
    };

    Ok((
        StatusCode::CREATED,
        responses::data("User registered successfully.", user),
    ))
}

/// The email's domain publishes a DNS MX record, so it can receive mail.
struct MailableDomain;

impl ValidationRule for MailableDomain {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        // Tests use made-up addresses, and shouldn't depend on the network.
        if matches!(laravel::config().app.env, Environment::Testing) {
            return Ok(());
        }

        let Some((_, domain)) = field.value.and_then(|value| value.as_str()?.rsplit_once('@')) else {
            return Ok(());
        };

        if !has_mx_record(domain).await? {
            return Err(field.reject("The :attribute domain can't receive email."));
        }

        Ok(())
    }
}

async fn has_mx_record(domain: &str) -> laravel::Result<bool> {
    let resolver = TokioResolver::builder_tokio()?.build()?;

    // The trailing dot stops the resolver from trying the host's search domains.
    let Ok(lookup) = resolver.mx_lookup(format!("{domain}.")).await else {
        return Ok(false);
    };

    // A lone "." is a domain declaring that it accepts no mail (RFC 7505).
    Ok(lookup
        .answers()
        .iter()
        .any(|record| matches!(&record.data, RData::MX(mx) if !mx.exchange.is_root())))
}
