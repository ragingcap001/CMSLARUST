use laravel::model::update;
use serde_json::json;

use crate::events::ContentChanged;
use crate::models::{Post, PostStatus};

pub async fn publish(mut post: Post) -> laravel::Result<Post> {
    let published_at = post
        .published_at
        .unwrap_or_else(|| laravel::now().timestamp());

    update!(post {
        status: PostStatus::Published,
        published_at,
    })
    .await?;

    emit_post_event("post.published", &post).await;

    Ok(post)
}

pub async fn unpublish(mut post: Post) -> laravel::Result<Post> {
    update!(post {
        status: PostStatus::Draft,
    })
    .await?;

    emit_post_event("post.updated", &post).await;

    Ok(post)
}

pub async fn publish_due_scheduled() -> laravel::Result<usize> {
    let due_posts = Post::query()
        .filter(Post::due_for_publish())
        .order_by(Post::published_at)
        .get()
        .await?;

    let count = due_posts.len();

    for post in due_posts {
        publish(post).await?;
    }

    Ok(count)
}

pub async fn emit_post_event(event_name: &str, post: &Post) {
    let event = ContentChanged {
        event_name: event_name.to_owned(),
        resource_type: "post".to_owned(),
        resource_id: post.id,
        payload: json!({
            "id": post.id,
            "title": post.title,
            "slug": post.slug,
            "status": post.status,
            "published_at": post.published_at,
        }),
    };

    if let Err(error) = event.dispatch().await {
        laravel::report(error);
    }
}
