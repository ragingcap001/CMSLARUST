use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("posts", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table
                .foreign_id("category_id")
                .nullable()
                .constrained()
                .null_on_delete();
            table
                .foreign_id("featured_media_id")
                .nullable()
                .references("media")
                .null_on_delete();
            table.string("title");
            table.string("slug").unique();
            table.text("excerpt").nullable();
            table.long_text("body");
            table.string("status").length(32).default("draft");
            table.boolean("is_featured").default(false);
            table.string("seo_title").nullable();
            table.string("seo_description").nullable();
            table.big_integer("views").default(0);
            table.timestamp("published_at").nullable();
            table.timestamps();

            table.index(["status", "published_at"]);
            table.index(["category_id", "status"]);
            table.index(["is_featured", "published_at"]);
        })
        .await
}
