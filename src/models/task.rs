use laravel::model::{BelongsTo, Faker, HasMany, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{Media, User};

/// Stored and returned in upper case. Requests may send either case.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum TaskStatus {
    #[serde(alias = "open")]
    Open,
    #[serde(alias = "in_progress")]
    InProgress,
    #[serde(alias = "close")]
    Close,
}

#[model]
pub struct Task {
    pub id: u64,
    pub user_id: u64,
    pub title: String,
    pub description: String,
    pub status: TaskStatus,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    #[serde(skip)]
    #[belongs_to]
    pub user: BelongsTo<User>,
    #[serde(skip)]
    #[has_many]
    pub media: HasMany<Media>,
}

impl Task {
    /// Where the task's attachments are stored on the `local` disk.
    pub fn directory(id: u64) -> String {
        format!("task-{id}")
    }
}

#[factory(Task)]
pub struct TaskFactory;

impl TaskFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Task> {
        create!(Task {
            user: User::factory(),
            title: fake.word(),
            description: fake.sentence(),
            status: TaskStatus::Open,
        })
    }
}
