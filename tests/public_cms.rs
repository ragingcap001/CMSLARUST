use app::http::handlers::public;
use app::models::{Category, CmsPage, CommentStatus, Post, User};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn home_and_published_article_views_render_markdown_and_increment_views(
    app: Application,
) -> laravel::Result<()> {
    let author = User::factory().author().create().await?;
    let category = create!(Category {
        name: "Systems",
        slug: "systems",
        description: "Low-level systems articles",
        sort_order: 1,
    })
    .await?;

    let post = create!(Post::factory().for_(Post::author, &author).published() {
        category: &category,
        title: "Rust Zero-Copy Parsing",
        slug: "rust-zero-copy-parsing",
        body: "## FastSlices\n\nBorrowing directly from input buffers.",
    })
    .await?;

    app.get(route!(public::home::show)?)
        .await
        .assert_ok()
        .assert_see("Rust Zero-Copy Parsing");

    app.get(route!(public::articles::show, &post)?)
        .await
        .assert_ok()
        .assert_see("Rust Zero-Copy Parsing")
        .assert_see("<h2>FastSlices</h2>");

    let refreshed = Post::find_or_fail(post.id).await?;
    assert_eq!(refreshed.views, 1);

    Ok(())
}

#[laravel::test]
async fn draft_posts_return_404_to_guests_but_allow_author_preview(
    app: Application,
) -> laravel::Result<()> {
    let author = User::factory().author().create().await?;
    let draft = create!(Post::factory().for_(Post::author, &author) {
        title: "Unpublished Draft Note",
        slug: "unpublished-draft-note",
    })
    .await?;

    app.get(route!(public::articles::show, &draft)?)
        .await
        .assert_not_found();

    app.acting_as(&author)
        .get(route!(public::articles::show, &draft)?)
        .await
        .assert_ok()
        .assert_see("Editorial Preview");

    Ok(())
}

#[laravel::test]
async fn readers_can_submit_comments_into_moderation_and_fetch_atom_feed(
    app: Application,
) -> laravel::Result<()> {
    let editor = User::factory().editor().create().await?;
    let post = Post::factory()
        .for_(Post::author, &editor)
        .published()
        .create()
        .await?;

    let page = create!(CmsPage::factory().for_(CmsPage::author, &editor).published() {
        title: "Colophon",
        slug: "colophon",
        body: "Built with **Laravel Rust**.",
    })
    .await?;

    app.get(route!(public::pages::show, &page)?)
        .await
        .assert_ok()
        .assert_see("Colophon")
        .assert_see("<strong>Laravel Rust</strong>");

    app.post(route!(public::comments::store, &post)?)
        .form([
            ("author_name", "Bola Tinubu"),
            ("author_email", "reader@example.com"),
            ("body", "Great breakdown of hybrid rendering!"),
        ])
        .await
        .assert_redirect();

    app.assert_database_has(
        "comments",
        json!({
            "post_id": post.id,
            "author_email": "reader@example.com",
            "status": CommentStatus::Pending,
        }),
    )
    .await;

    app.get(route!(public::feeds::atom)?)
        .await
        .assert_ok()
        .assert_see("<feed xmlns=\"http://www.w3.org/2005/Atom\">")
        .assert_see(&post.title);

    Ok(())
}
