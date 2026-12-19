use laravel::db::seeder;
use laravel::model::create;

use crate::models::{Task, User};

/// Seeds an empty database. One that already has users is left alone.
#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    if User::query().exists().await? {
        return Ok(());
    }

    let test_user = create!(User::factory() {
        name: "Test User",
        email: "test@example.com",
    })
    .await?;

    let mut users = User::factory().count(19).create().await?;
    users.push(test_user);

    Task::factory().count(100).recycle(&users).create().await?;

    Ok(())
}
