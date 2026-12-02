use app::http::handlers::admin;
use app::models::{Comment, CommentStatus, Post, PostStatus, User};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn studio_enforces_authentication_and_role_boundaries(app: Application) -> laravel::Result<()> {
    app.get(route!(admin::dashboard::show)?)
        .await
        .assert_redirect_to("/login");

    let reader = User::factory().create().await?;
    app.acting_as(&reader)
        .get(route!(admin::dashboard::show)?)
        .await
        .assert_forbidden();

    let author = User::factory().author().create().await?;
    app.acting_as(&author)
        .get(route!(admin::dashboard::show)?)
        .await
        .assert_ok()
        .assert_see("Overview Dashboard");

    // Authors cannot access Admin-only site settings
    app.acting_as(&author)
        .get(route!(admin::settings::edit)?)
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn authors_create_drafts_and_editors_publish_and_moderate(
    app: Application,
) -> laravel::Result<()> {
    let author = User::factory().author().create().await?;
    let editor = User::factory().editor().create().await?;

    app.acting_as(&author)
        .post(route!(admin::posts::store)?)
        .form([
            ("title", "Typed SQL Queries in Rust"),
            ("body", "## Compile-Time Guarantees\n\nEvery column is checked."),
            ("status", "draft"),
        ])
        .await
        .assert_redirect();

    let post = Post::first_where(Post::slug.eq("typed-sql-queries-in-rust"))
        .await?
        .expect("post was created");
    assert_eq!(post.user_id, author.id);
    assert_eq!(post.status, PostStatus::Draft);

    // Editor publishes the draft via the published_posts sub-resource
    app.acting_as(&editor)
        .post(route!(admin::published_posts::store, &post)?)
        .from(route!(admin::posts::index)?)
        .await
        .assert_redirect();

    let published = Post::find_or_fail(post.id).await?;
    assert_eq!(published.status, PostStatus::Published);
    assert!(published.published_at.is_some());

    // Editor approves a pending comment
    let comment = create!(Comment {
        post: &published,
        author_name: "Ngozi",
        author_email: "ngozi@example.com",
        body: "Clean architecture!",
        status: CommentStatus::Pending,
    })
    .await?;

    app.acting_as(&editor)
        .patch(route!(admin::comments::update, &comment)?)
        .from(route!(admin::comments::index)?)
        .form([("status", "approved")])
        .await
        .assert_redirect();

    let moderated = Comment::find_or_fail(comment.id).await?;
    assert_eq!(moderated.status, CommentStatus::Approved);

    Ok(())
}
