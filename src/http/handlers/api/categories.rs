use laravel::prelude::*;

use crate::models::{Category, Post};

pub async fn index() -> laravel::Result<Json<Vec<Category>>> {
    let categories = Category::query()
        .with_count(Category::posts.query(|p| p.filter(Post::is_live())))
        .order_by(Category::sort_order)
        .order_by(Category::name)
        .get()
        .await?;

    Ok(Json(categories))
}
