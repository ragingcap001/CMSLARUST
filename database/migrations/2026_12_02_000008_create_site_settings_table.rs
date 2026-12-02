use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("site_settings", |table| {
            table.id();
            table.string("key").unique();
            table.text("value").nullable();
            table.string("group_name").length(64).default("general");
            table.timestamps();

            table.index("group_name");
        })
        .await
}
