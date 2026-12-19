use app::seeders;
use laravel::testing::prelude::*;

#[laravel::test]
async fn seeding_fills_only_an_empty_database(app: Application) {
    app.seed(seeders::database).await;
    app.seed(seeders::database).await;

    app.assert_database_count("users", 20).await;
    app.assert_database_count("tasks", 100).await;
}
