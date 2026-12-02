use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("categories", |table| {
            table.id();
            table.string("name");
            table.string("slug").unique();
            table.text("description").nullable();
            table.integer("sort_order").default(0);
            table.timestamps();

            table.index("sort_order");
        })
        .await
}
