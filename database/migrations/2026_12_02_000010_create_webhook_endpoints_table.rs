use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("webhook_endpoints", |table| {
            table.id();
            table.string("name");
            table.string("url");
            table.string("secret");
            table.json("events");
            table.boolean("is_active").default(true);
            table.timestamp("last_triggered_at").nullable();
            table.integer("last_status_code").nullable();
            table.timestamps();

            table.index("is_active");
        })
        .await
}
