use laravel::queue::{Queueable, job};
use laravel::storage;

use crate::models::Task;

/// Removes a deleted task's attachments. Queued so a storage failure is retried.
#[derive(Queueable)]
pub struct DeleteTaskFiles {
    pub task_id: u64,
}

#[job(tries = 5)]
impl DeleteTaskFiles {
    pub async fn handle(self) -> laravel::Result<()> {
        storage::disk("local")?
            .delete_directory(&Task::directory(self.task_id))
            .await?;

        Ok(())
    }
}
