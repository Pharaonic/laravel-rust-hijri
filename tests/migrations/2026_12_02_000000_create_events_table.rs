use laravel::db::Transaction;

pub(crate) async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("events", |table| {
            table.id();
            table.string("name");
            table.date("starts_on");
            table.date("ends_on").nullable();
        })
        .await
}
