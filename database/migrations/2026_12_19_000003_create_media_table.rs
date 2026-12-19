use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("media", |table| {
            table.id();
            table.foreign_id("task_id").constrained().cascade_on_delete();
            table.string("file_name");
            table.string("original_file_name");
            table.string("mime_type");
            table.string("extension");
            table.big_integer("size");
            table.string("path");
            table.timestamps();
        })
        .await
}
