use laravel::model::model;
use laravel::time::{Dates, Timestamp, ToSpan};

#[model]
pub struct ErrorLog {
    pub id: u64,
    pub error_id: String,
    pub class: String,
    pub function: String,
    pub message: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl ErrorLog {
    /// Deletes records older than 30 days.
    pub async fn prune() -> laravel::Result<()> {
        Self::query()
            .filter(Self::created_at.lt(laravel::now().minus(30.days())))
            .delete()
            .await?;

        Ok(())
    }
}
