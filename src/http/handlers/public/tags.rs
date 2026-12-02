use laravel::head::{self, Head};
use laravel::prelude::*;
use laravel::view::View;

use crate::actions;
use crate::models::{Comment, Post, Tag};

pub async fn show(tag: Tag) -> laravel::Result<View> {
    let settings = actions::settings::load().await?;

    let posts = tag
        .posts()
        .query()
        .filter(Post::is_live())
        .with((Post::author, Post::category, Post::featured_media, Post::tags))
        .with_count(Post::comments.query(|c| c.filter(Comment::is_approved())))
        .order_by(Post::published_at.desc())
        .order_by(Post::id.desc())
        .paginate(u64::from(settings.posts_per_page))
        .await?;

    head::merge(
        Head::new()
            .title(format!("#{}", tag.name))
            .description(format!("Articles tagged with #{}.", tag.name))
            .paginated(&posts),
    );

    Ok(view("public.tag_show", data! { tag, posts }))
}
