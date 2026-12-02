use laravel::head::{self, Head};
use laravel::prelude::*;
use laravel::view::View;

use crate::actions;
use crate::models::{Category, Comment, Post};

pub async fn show(category: Category) -> laravel::Result<View> {
    let settings = actions::settings::load().await?;

    let posts = category
        .posts()
        .filter(Post::is_live())
        .with((Post::author, Post::category, Post::featured_media, Post::tags))
        .with_count(Post::comments.query(|c| c.filter(Comment::is_approved())))
        .order_by(Post::published_at.desc())
        .order_by(Post::id.desc())
        .paginate(u64::from(settings.posts_per_page))
        .await?;

    let description = category
        .description
        .clone()
        .unwrap_or_else(|| format!("Articles filed under {}.", category.name));

    head::merge(
        Head::new()
            .title(&category.name)
            .description(description)
            .paginated(&posts),
    );

    Ok(view("public.category_show", data! { category, posts }))
}
