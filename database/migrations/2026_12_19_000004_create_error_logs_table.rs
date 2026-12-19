use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("error_logs", |table| {
            table.id();
            table.string("error_id").unique();
            table.string("class");
            table.string("function");
            table.text("message");
            table.timestamps();
        })
        .await
}
