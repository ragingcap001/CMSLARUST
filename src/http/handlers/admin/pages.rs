use laravel::head::{self, Head};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::view::View;
use serde_json::json;

use crate::actions;
use crate::events::ContentChanged;
use crate::models::{CmsPage, PagePolicy, PageStatus, User};

#[laravel::input]
#[validate(authenticated)]
pub struct PageForm {
    #[validate(required, max_length(255))]
    pub title: String,
    #[validate(max_length(255))]
    pub slug: Option<String>,
    #[validate(max_length(500))]
    pub summary: Option<String>,
    #[validate(required)]
    pub body: String,
    #[validate(one_of("default", "landing", "full_width"))]
    pub template: String,
    #[serde(default)]
    pub status: PageStatus,
    #[serde(default)]
    pub show_in_nav: bool,
    #[serde(default)]
    pub nav_order: i32,
    #[validate(max_length(255))]
    pub seo_title: Option<String>,
    #[validate(max_length(320))]
    pub seo_description: Option<String>,
}

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<View> {
    user.authorize(PagePolicy::create, ()).await?;

    let pages = CmsPage::query()
        .with(CmsPage::author)
        .order_by(CmsPage::nav_order)
        .order_by(CmsPage::title)
        .paginate(20)
        .await?;

    head::merge(Head::new().title("Pages"));

    Ok(view("admin.pages_index", data! { pages }))
}

pub async fn create(Authenticated(user): Authenticated<User>) -> laravel::Result<View> {
    user.authorize(PagePolicy::create, ()).await?;

    head::merge(Head::new().title("New Page"));

    Ok(view("admin.pages_form", data! { page => None::<CmsPage> }))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<PageForm>,
) -> laravel::Result<Redirect> {
    user.authorize(PagePolicy::create, ()).await?;

    let slug = actions::slugs::unique_page_slug(
        form.slug.as_deref().unwrap_or(""),
        &form.title,
        None,
    )
    .await?;

    let published_at = (form.status == PageStatus::Published).then(|| laravel::now().timestamp());

    let page = create!(CmsPage {
        author: &user,
        title: &form.title,
        slug: &slug,
        summary: form.summary.as_deref(),
        body: &form.body,
        template: &form.template,
        status: form.status,
        show_in_nav: form.show_in_nav,
        nav_order: form.nav_order,
        seo_title: form.seo_title.as_deref(),
        seo_description: form.seo_description.as_deref(),
        published_at,
    })
    .await?;

    if page.status == PageStatus::Published {
        emit_page_event("page.published", &page).await;
    }

    Ok(redirect!(edit, &page).with("status", "Page created."))
}

pub async fn edit(
    Authenticated(user): Authenticated<User>,
    cms_page: CmsPage,
) -> laravel::Result<View> {
    user.authorize(PagePolicy::update, &cms_page).await?;

    head::merge(Head::new().title(format!("Edit Page: {}", cms_page.title)));

    Ok(view("admin.pages_form", data! { page => Some(cms_page) }))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut cms_page: CmsPage,
    Valid(form): Valid<PageForm>,
) -> laravel::Result<Redirect> {
    user.authorize(PagePolicy::update, &cms_page).await?;

    let was_published = cms_page.status == PageStatus::Published;

    let slug = actions::slugs::unique_page_slug(
        form.slug.as_deref().unwrap_or(&cms_page.slug),
        &form.title,
        Some(cms_page.id),
    )
    .await?;

    let published_at = if form.status == PageStatus::Published {
        cms_page
            .published_at
            .or_else(|| Some(laravel::now().timestamp()))
    } else {
        cms_page.published_at
    };

    update!(cms_page {
        title: &form.title,
        slug: &slug,
        summary: form.summary.as_deref(),
        body: &form.body,
        template: &form.template,
        status: form.status,
        show_in_nav: form.show_in_nav,
        nav_order: form.nav_order,
        seo_title: form.seo_title.as_deref(),
        seo_description: form.seo_description.as_deref(),
        published_at,
    })
    .await?;

    let event_name = if !was_published && cms_page.status == PageStatus::Published {
        "page.published"
    } else {
        "page.updated"
    };

    emit_page_event(event_name, &cms_page).await;

    Ok(redirect!(edit, &cms_page).with("status", "Page updated."))
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    cms_page: CmsPage,
) -> laravel::Result<Redirect> {
    user.authorize(PagePolicy::delete, &cms_page).await?;

    let page_id = cms_page.id;
    let slug = cms_page.slug.clone();
    let title = cms_page.title.clone();

    cms_page.delete().await?;

    let event = ContentChanged {
        event_name: "page.deleted".to_owned(),
        resource_type: "page".to_owned(),
        resource_id: page_id,
        payload: json!({
            "id": page_id,
            "slug": slug,
            "title": title,
        }),
    };

    if let Err(error) = event.dispatch().await {
        laravel::report(error);
    }

    Ok(redirect!(index).with("status", "Page deleted."))
}

async fn emit_page_event(event_name: &str, page: &CmsPage) {
    let event = ContentChanged {
        event_name: event_name.to_owned(),
        resource_type: "page".to_owned(),
        resource_id: page.id,
        payload: json!({
            "id": page.id,
            "title": page.title,
            "slug": page.slug,
            "status": page.status,
            "template": page.template,
        }),
    };

    if let Err(error) = event.dispatch().await {
        laravel::report(error);
    }
}
