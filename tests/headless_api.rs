use app::models::{ApiToken, Post, PostStatus, User};
use laravel::db::Json as DbJson;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn public_headless_endpoints_expose_site_metadata_and_live_posts(
    app: Application,
) -> laravel::Result<()> {
    let editor = User::factory().editor().create().await?;

    let live = create!(Post::factory().for_(Post::author, &editor).published() {
        title: "Headless JSON Delivery",
        slug: "headless-json-delivery",
        body: "Hello **API** world.",
    })
    .await?;

    create!(Post::factory().for_(Post::author, &editor) {
        title: "Secret Draft",
        slug: "secret-draft",
    })
    .await?;

    app.get("/api/v1/site")
        .await
        .assert_ok()
        .assert_json(json!({
            "framework": { "name": "laravel-rust" },
        }));

    app.get("/api/v1/posts")
        .await
        .assert_ok()
        .assert_json(json!({
            "total": 1,
            "data": [
                {
                    "id": live.id,
                    "slug": "headless-json-delivery",
                }
            ],
        }));

    app.get("/api/v1/posts/secret-draft")
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test]
async fn bearer_api_tokens_authenticate_and_enforce_write_abilities(
    app: Application,
) -> laravel::Result<()> {
    let editor = User::factory().editor().create().await?;

    app.post("/api/v1/posts")
        .json(json!({ "title": "Unauthorized", "body": "Nope" }))
        .await
        .assert_unauthorized();

    let (read_only_plain, read_only_hash) = ApiToken::generate_plain_and_hash();
    create!(ApiToken {
        user: &editor,
        name: "Read Only Token",
        token_hash: &read_only_hash,
        abilities: DbJson(vec!["content:read".to_owned()]),
    })
    .await?;

    app.post("/api/v1/posts")
        .token(&read_only_plain)
        .json(json!({
            "title": "Blocked Write",
            "body": "Read-only tokens cannot mutate posts.",
        }))
        .await
        .assert_forbidden();

    let (write_plain, write_hash) = ApiToken::generate_plain_and_hash();
    create!(ApiToken {
        user: &editor,
        name: "CI Publisher",
        token_hash: &write_hash,
        abilities: DbJson(vec!["content:read".to_owned(), "content:write".to_owned()]),
    })
    .await?;

    let created = app
        .post("/api/v1/posts")
        .token(&write_plain)
        .json(json!({
            "title": "Published Over REST",
            "body": "## API First\n\nCreated with a bearer token.",
            "status": "published",
        }))
        .await;

    created.assert_created().assert_json(json!({
        "title": "Published Over REST",
        "slug": "published-over-rest",
        "status": "published",
    }));

    let post = Post::first_where(Post::slug.eq("published-over-rest"))
        .await?
        .expect("API post persisted");
    assert_eq!(post.status, PostStatus::Published);

    app.delete(&format!("/api/v1/posts/{}", post.id))
        .token(&write_plain)
        .await
        .assert_no_content();

    Ok(())
}
