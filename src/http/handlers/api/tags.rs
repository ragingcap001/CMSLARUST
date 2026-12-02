use laravel::prelude::*;

use crate::models::{Post, Tag};

pub async fn index() -> laravel::Result<Json<Vec<Tag>>> {
    let tags = Tag::query()
        .with_count(Tag::posts.query(|p| p.filter(Post::is_live())))
        .order_by(Tag::name)
        .get()
        .await?;

    Ok(Json(tags))
}
