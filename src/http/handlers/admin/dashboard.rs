use laravel::head::{self, Head};
use laravel::prelude::*;
use laravel::view::View;

use crate::models::{
    Category, CmsPage, Comment, CommentStatus, Media, Post, PostStatus, Tag, User, WebhookEndpoint,
};

#[laravel::auth::page(home)]
pub async fn show(Authenticated(user): Authenticated<User>) -> laravel::Result<View> {
    let published_posts = Post::query()
        .filter(Post::status.eq(PostStatus::Published))
        .count()
        .await?;
    let draft_posts = Post::query()
        .filter(Post::status.eq(PostStatus::Draft))
        .count()
        .await?;
    let scheduled_posts = Post::query()
        .filter(Post::status.eq(PostStatus::Scheduled))
        .count()
        .await?;
    let total_views = Post::query().sum(Post::views).await?.unwrap_or(0);

    let total_pages = CmsPage::query().count().await?;
    let total_categories = Category::query().count().await?;
    let total_tags = Tag::query().count().await?;
    let total_media = Media::query().count().await?;
    let pending_comments = Comment::query()
        .filter(Comment::status.eq(CommentStatus::Pending))
        .count()
        .await?;
    let active_webhooks = WebhookEndpoint::query()
        .filter(WebhookEndpoint::is_active.eq(true))
        .count()
        .await?;

    let mut recent_posts_query = Post::query().with((Post::author, Post::category));
    if !user.is_editor_or_admin() {
        recent_posts_query = recent_posts_query.filter(Post::user_id.eq(user.id));
    }

    let recent_posts = recent_posts_query
        .order_by(Post::updated_at.desc())
        .order_by(Post::id.desc())
        .limit(6)
        .get()
        .await?;

    let moderation_queue = if user.is_editor_or_admin() {
        Comment::query()
            .filter(Comment::status.eq(CommentStatus::Pending))
            .with(Comment::post)
            .order_by(Comment::created_at.desc())
            .limit(5)
            .get()
            .await?
    } else {
        Vec::new()
    };

    head::merge(Head::new().title("Dashboard"));

    Ok(view(
        "admin.dashboard",
        data! {
            stats => data! {
                published_posts,
                draft_posts,
                scheduled_posts,
                total_views,
                total_pages,
                total_categories,
                total_tags,
                total_media,
                pending_comments,
                active_webhooks,
            },
            recent_posts,
            moderation_queue,
        },
    ))
}
