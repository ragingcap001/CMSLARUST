use laravel::http::{Next, Request, Response, middleware};
use laravel::prelude::*;

use crate::actions;
use crate::models::{Category, CmsPage, Comment, CommentStatus, User, UserPolicy};

#[middleware]
pub async fn share_cms_context(request: Request, next: Next) -> laravel::Result<Response> {
    let current_user: Option<User> = request.user().await.unwrap_or(None);
    let site = actions::settings::load().await.unwrap_or_default();

    let nav_pages = CmsPage::query()
        .filter(CmsPage::in_navigation())
        .order_by(CmsPage::nav_order)
        .order_by(CmsPage::title)
        .get()
        .await
        .unwrap_or_default();

    let nav_categories = Category::query()
        .order_by(Category::sort_order)
        .order_by(Category::name)
        .limit(8)
        .get()
        .await
        .unwrap_or_default();

    let pending_comments_count = if current_user
        .as_ref()
        .is_some_and(User::is_editor_or_admin)
    {
        Comment::query()
            .filter(Comment::status.eq(CommentStatus::Pending))
            .count()
            .await
            .unwrap_or(0)
    } else {
        0
    };

    laravel::view::share("current_user", current_user);
    laravel::view::share("site", site);
    laravel::view::share("nav_pages", nav_pages);
    laravel::view::share("nav_categories", nav_categories);
    laravel::view::share("pending_comments_count", pending_comments_count);
    laravel::view::share("current_path", request.path().to_owned());

    Ok(next.run(request).await)
}

#[middleware]
pub async fn require_studio_access(request: Request, next: Next) -> laravel::Result<Response> {
    request.authorize(UserPolicy::access_studio, ()).await?;

    Ok(next.run(request).await)
}
