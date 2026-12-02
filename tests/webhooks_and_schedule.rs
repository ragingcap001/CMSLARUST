use app::actions;
use app::jobs::DeliverWebhook;
use app::models::{Post, PostStatus, User, WebhookEndpoint};
use laravel::db::Json as DbJson;
use laravel::http::{Method, client};
use laravel::model::create;
use laravel::queue;
use laravel::testing::prelude::*;

#[laravel::test]
async fn publishing_a_post_queues_webhooks_and_job_signs_hmac_payload(
    app: Application,
) -> laravel::Result<()> {
    let queue_fake = queue::fake();
    let editor = User::factory().editor().create().await?;

    let endpoint = create!(WebhookEndpoint {
        name: "Edge Cache Hook",
        url: "https://hooks.example.com/cms",
        secret: "whsec_test_secret_key",
        events: DbJson(vec!["post.published".to_owned()]),
        is_active: true,
    })
    .await?;

    let draft = Post::factory()
        .for_(Post::author, &editor)
        .create()
        .await?;

    let published = actions::posts::publish(draft).await?;

    queue_fake.assert_pushed_where::<DeliverWebhook>(|job| {
        job.endpoint_id == endpoint.id
            && job.event_name == "post.published"
            && job.resource_id == published.id
    });

    let http = client::fake().with("hooks.example.com/*", 200);

    app.job(DeliverWebhook {
        endpoint_id: endpoint.id,
        delivery_id: "deliv_01".to_owned(),
        event_name: "post.published".to_owned(),
        resource_type: "post".to_owned(),
        resource_id: published.id,
        payload: json!({ "slug": published.slug }),
    })
    .await
    .assert_succeeded();

    http.assert_sent(|request| {
        request.method() == Method::POST
            && request.url() == "https://hooks.example.com/cms"
            && request.has_header("x-cms-event", "post.published")
            && request
                .header("x-cms-signature-256")
                .is_some_and(|sig| sig.starts_with("sha256="))
    });

    let updated_endpoint = WebhookEndpoint::find_or_fail(endpoint.id).await?;
    assert_eq!(updated_endpoint.last_status_code, Some(200));
    assert!(updated_endpoint.last_triggered_at.is_some());

    Ok(())
}

#[laravel::test]
async fn scheduled_posts_publish_when_due(app: Application) -> laravel::Result<()> {
    let queue_fake = queue::fake();
    let author = User::factory().author().create().await?;

    let scheduled = Post::factory()
        .for_(Post::author, &author)
        .scheduled()
        .create()
        .await?;

    assert_eq!(actions::posts::publish_due_scheduled().await?, 0);

    app.travel(25.hours());

    assert_eq!(actions::posts::publish_due_scheduled().await?, 1);

    let refreshed = Post::find_or_fail(scheduled.id).await?;
    assert_eq!(refreshed.status, PostStatus::Published);
    queue_fake.assert_nothing_pushed();

    Ok(())
}
