use laravel::db::Transaction;

/// PostgreSQL doesn't index foreign keys by itself.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("tasks", |table| {
            table.index(["user_id", "id"]);
        })
        .await?;

    tx.schema()
        .alter("media", |table| {
            table.index("task_id");
        })
        .await?;

    tx.schema()
        .alter("personal_access_tokens", |table| {
            table.index("user_id");
        })
        .await
}
