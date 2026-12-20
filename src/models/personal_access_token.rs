use laravel::model::{create, model};
use laravel::time::{Dates, Timestamp, ToSpan};
use sha2::{Digest, Sha256};

use crate::config::auth::ApiTokenSettings;

/// A bearer token. Only its SHA-256 hash is stored.
#[model]
pub struct PersonalAccessToken {
    pub id: u64,
    pub user_id: u64,
    pub name: String,
    #[serde(skip)]
    pub token: String,
    pub expires_at: Timestamp,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl PersonalAccessToken {
    /// Creates a token and returns its plain text, which can't be recovered later.
    pub async fn issue(user_id: u64) -> laravel::Result<String> {
        let plain = laravel::str::random(48);
        let lifetime = laravel::config().section::<ApiTokenSettings>().expiration_minutes;

        create!(PersonalAccessToken {
            user_id: user_id,
            name: "API token",
            token: hash(&plain),
            expires_at: laravel::now().plus(lifetime.minutes()),
        })
        .await?;

        Ok(plain)
    }

    /// The unexpired token matching the given plain text.
    pub async fn find_active(plain: &str) -> laravel::Result<Option<Self>> {
        let token = Self::first_where(Self::token.eq(hash(plain))).await?;

        Ok(token.filter(|token| !token.expires_at.is_past()))
    }

    pub async fn prune_expired() -> laravel::Result<()> {
        Self::query()
            .filter(Self::expires_at.lt(laravel::now()))
            .delete()
            .await?;

        Ok(())
    }

    pub async fn revoke(plain: &str) -> laravel::Result<()> {
        Self::query().filter(Self::token.eq(hash(plain))).delete().await?;

        Ok(())
    }

    pub async fn revoke_all(user_id: u64) -> laravel::Result<()> {
        Self::query().filter(Self::user_id.eq(user_id)).delete().await?;

        Ok(())
    }
}

fn hash(plain: &str) -> String {
    hex::encode(Sha256::digest(plain))
}
