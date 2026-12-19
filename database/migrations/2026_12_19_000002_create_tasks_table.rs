use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("tasks", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("title");
            table.string("description");
            table.enumeration("status", ["OPEN", "IN_PROGRESS", "CLOSE"]);
            table.timestamps();
        })
        .await
}
