use laravel::auth::Auth;
use laravel::head;
use laravel::prelude::*;
use laravel::view::View;

use crate::actions;
use crate::models::{CmsPage, PagePolicy, User};

pub async fn show(auth: Auth<User>, mut cms_page: CmsPage) -> laravel::Result<View> {
    auth.authorize(PagePolicy::view, &cms_page).await?;

    cms_page.load(CmsPage::author).await?;

    let body_html = actions::markdown::render_html(&cms_page.body);
    let is_preview = !cms_page.is_publicly_visible();

    head::merge(&cms_page);

    Ok(view(
        "public.page_show",
        data! {
            page => cms_page,
            is_preview,
        },
    )
    .with_html("body_html", body_html))
}
