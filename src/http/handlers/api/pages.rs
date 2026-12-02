use laravel::http::{Created, NoContent};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::{Sometimes, ValidRequest};
use serde::Serialize;
use serde_json::json;

use crate::actions;
use crate::events::ContentChanged;
use crate::http::handlers::api::ensure_write_token;
use crate::models::{CmsPage, PagePolicy, PageStatus, User};

#[laravel::input]
#[validate(authenticated)]
pub struct CreatePagePayload {
    #[validate(required, max_length(255))]
    pub title: String,
    #[validate(max_length(255))]
    pub slug: Option<String>,
    #[validate(max_length(500))]
    pub summary: Option<String>,
    #[validate(required)]
    pub body: String,
    #[serde(default = "default_template")]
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

fn default_template() -> String {
    "default".to_owned()
}

#[laravel::input(fills = CmsPage)]
#[validate(authenticated)]
pub struct UpdatePagePayload {
    #[validate(required, max_length(255))]
    pub title: Sometimes<String>,
    #[validate(max_length(500))]
    pub summary: Sometimes<Option<String>>,
    #[validate(required)]
    pub body: Sometimes<String>,
    #[validate(one_of("default", "landing", "full_width"))]
    pub template: Sometimes<String>,
    pub status: Sometimes<PageStatus>,
    pub show_in_nav: Sometimes<bool>,
    pub nav_order: Sometimes<i32>,
    #[validate(max_length(255))]
    pub seo_title: Sometimes<Option<String>>,
    #[validate(max_length(320))]
    pub seo_description: Sometimes<Option<String>>,
}

#[derive(Serialize)]
pub struct ApiPageResource {
    #[serde(flatten)]
    pub page: CmsPage,
    pub body_html: String,
}

impl ApiPageResource {
    fn from_page(page: CmsPage) -> Self {
        let body_html = actions::markdown::render_string(&page.body);
        Self { page, body_html }
    }
}

pub async fn index() -> laravel::Result<Json<Vec<ApiPageResource>>> {
    let pages = CmsPage::query()
        .filter(CmsPage::is_live())
        .with(CmsPage::author)
        .order_by(CmsPage::nav_order)
        .order_by(CmsPage::title)
        .get()
        .await?;

    Ok(Json(pages.into_iter().map(ApiPageResource::from_page).collect()))
}

pub async fn show(mut cms_page: CmsPage) -> laravel::Result<Json<ApiPageResource>> {
    if !cms_page.is_publicly_visible() {
        laravel::abort!(404, "Page not found.");
    }

    cms_page.load(CmsPage::author).await?;

    Ok(Json(ApiPageResource::from_page(cms_page)))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    payload: ValidRequest<CreatePagePayload>,
) -> laravel::Result<Created<ApiPageResource>> {
    ensure_write_token(payload.request()).await?;
    user.authorize(PagePolicy::create, ()).await?;

    let slug = actions::slugs::unique_page_slug(
        payload.slug.as_deref().unwrap_or(""),
        &payload.title,
        None,
    )
    .await?;

    let published_at =
        (payload.status == PageStatus::Published).then(|| laravel::now().timestamp());

    let mut page = create!(CmsPage {
        author: &user,
        title: &payload.title,
        slug: &slug,
        summary: payload.summary.as_deref(),
        body: &payload.body,
        template: &payload.template,
        status: payload.status,
        show_in_nav: payload.show_in_nav,
        nav_order: payload.nav_order,
        seo_title: payload.seo_title.as_deref(),
        seo_description: payload.seo_description.as_deref(),
        published_at,
    })
    .await?;

    page.load(CmsPage::author).await?;

    if page.status == PageStatus::Published {
        emit_page_event("page.published", &page).await;
    }

    Ok(Created(ApiPageResource::from_page(page)))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut cms_page: CmsPage,
    payload: ValidRequest<UpdatePagePayload>,
) -> laravel::Result<Json<ApiPageResource>> {
    ensure_write_token(payload.request()).await?;
    user.authorize(PagePolicy::update, &cms_page).await?;

    let was_published = cms_page.status == PageStatus::Published;
    let (form, _) = payload.into_parts();

    update!(cms_page { ..form }).await?;

    if cms_page.status == PageStatus::Published && cms_page.published_at.is_none() {
        update!(cms_page {
            published_at: laravel::now(),
        })
        .await?;
    }

    cms_page.load(CmsPage::author).await?;

    let event_name = if !was_published && cms_page.status == PageStatus::Published {
        "page.published"
    } else {
        "page.updated"
    };

    emit_page_event(event_name, &cms_page).await;

    Ok(Json(ApiPageResource::from_page(cms_page)))
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    cms_page: CmsPage,
    request: Request,
) -> laravel::Result<NoContent> {
    ensure_write_token(&request).await?;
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

    Ok(NoContent)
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
        }),
    };

    if let Err(error) = event.dispatch().await {
        laravel::report(error);
    }
}
