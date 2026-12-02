use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("pages", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("title");
            table.string("slug").unique();
            table.text("summary").nullable();
            table.long_text("body");
            table.string("template").length(64).default("default");
            table.string("status").length(32).default("draft");
            table.boolean("show_in_nav").default(false);
            table.integer("nav_order").default(0);
            table.string("seo_title").nullable();
            table.string("seo_description").nullable();
            table.timestamp("published_at").nullable();
            table.timestamps();

            table.index(["status", "show_in_nav", "nav_order"]);
        })
        .await
}
