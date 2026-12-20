use app::models::{ErrorLog, PersonalAccessToken, User};
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::ToSpan;

#[laravel::test]
async fn only_expired_tokens_are_pruned(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    PersonalAccessToken::issue(user.id).await?;
    app.travel(31.days());
    let current = PersonalAccessToken::issue(user.id).await?;

    PersonalAccessToken::prune_expired().await?;

    assert_eq!(PersonalAccessToken::query().count().await?, 1);
    assert!(PersonalAccessToken::find_active(&current).await?.is_some());

    Ok(())
}

#[laravel::test]
async fn error_logs_are_kept_for_thirty_days(app: Application) -> laravel::Result<()> {
    let record = async |error_id: &str| {
        create!(ErrorLog {
            error_id: error_id,
            class: "api",
            function: "GET /",
            message: "boom",
        })
        .await
    };
    record("old").await?;
    app.travel(31.days());
    record("recent").await?;

    ErrorLog::prune().await?;

    let kept: Vec<String> = ErrorLog::query().pluck(ErrorLog::error_id).await?;
    assert_eq!(kept, ["recent"]);

    Ok(())
}
