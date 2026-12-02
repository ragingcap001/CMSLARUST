use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("media", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("title");
            table.string("alt_text").nullable();
            table.string("disk").length(32).default("public");
            table.string("path");
            table.string("original_name");
            table.string("mime_type").length(128);
            table.big_integer("size_bytes").default(0);
            table.timestamps();

            table.index(["user_id", "created_at"]);
        })
        .await
}
