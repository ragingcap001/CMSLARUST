use laravel::prelude::*;
use serde_json::json;

use crate::actions;
use crate::models::{Category, CmsPage, Post};

pub async fn show() -> laravel::Result<Json<serde_json::Value>> {
    let settings = actions::settings::load().await?;

    let navigation = CmsPage::query()
        .filter(CmsPage::in_navigation())
        .order_by(CmsPage::nav_order)
        .order_by(CmsPage::title)
        .get()
        .await?;

    let categories = Category::query()
        .with_count(Category::posts.query(|p| p.filter(Post::is_live())))
        .order_by(Category::sort_order)
        .order_by(Category::name)
        .get()
        .await?;

    Ok(Json(json!({
        "site": settings,
        "navigation": navigation,
        "categories": categories,
        "framework": {
            "name": "laravel-rust",
            "version": laravel::VERSION,
        },
    })))
}
