use laravel::http::{Created, NoContent};
use laravel::model::{create, update};
use laravel::pagination::Paginator;
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::validation::{Sometimes, ValidRequest};
use serde::Serialize;
use serde_json::json;

use crate::actions;
use crate::events::ContentChanged;
use crate::http::handlers::api::ensure_write_token;
use crate::models::{Category, Comment, Media, Post, PostPolicy, PostStatus, Tag, User};

#[laravel::query]
#[derive(Serialize)]
pub struct ApiPostFilters {
    pub q: Option<String>,
    pub category: Option<String>,
    pub tag: Option<String>,
    pub featured: Option<bool>,
    #[default = 12]
    #[validate(min_value(1), max_value(100))]
    pub per_page: u32,
}

#[laravel::input]
#[validate(authenticated)]
pub struct CreatePostPayload {
    #[validate(required, max_length(255))]
    pub title: String,
    #[validate(max_length(255))]
    pub slug: Option<String>,
    #[validate(max_length(1000))]
    pub excerpt: Option<String>,
    #[validate(required)]
    pub body: String,
    #[validate(exists(Category::id))]
    pub category_id: Option<i64>,
    #[validate(exists(Media::id))]
    pub featured_media_id: Option<i64>,
    #[serde(default)]
    pub status: PostStatus,
    #[serde(default)]
    pub is_featured: bool,
    #[validate(max_length(255))]
    pub seo_title: Option<String>,
    #[validate(max_length(320))]
    pub seo_description: Option<String>,
    pub published_at: Option<Timestamp>,
    #[serde(default)]
    #[validate(bail, max_items(30), each(exists(Tag::id)))]
    pub tag_ids: Vec<i64>,
}

#[laravel::input(fills = Post)]
#[validate(authenticated)]
pub struct UpdatePostPayload {
    #[validate(required, max_length(255))]
    pub title: Sometimes<String>,
    #[validate(max_length(1000))]
    pub excerpt: Sometimes<Option<String>>,
    #[validate(required)]
    pub body: Sometimes<String>,
    #[validate(exists(Category::id))]
    pub category_id: Sometimes<Option<i64>>,
    #[validate(exists(Media::id))]
    pub featured_media_id: Sometimes<Option<i64>>,
    pub status: Sometimes<PostStatus>,
    pub is_featured: Sometimes<bool>,
    #[validate(max_length(255))]
    pub seo_title: Sometimes<Option<String>>,
    #[validate(max_length(320))]
    pub seo_description: Sometimes<Option<String>>,
    pub published_at: Sometimes<Option<Timestamp>>,
}

#[derive(Serialize)]
pub struct ApiPostResource {
    #[serde(flatten)]
    pub post: Post,
    pub summary: String,
    pub body_html: String,
    pub reading_minutes: usize,
    pub featured_image_url: Option<String>,
}

impl ApiPostResource {
    fn from_post(post: Post) -> Self {
        let summary = post.summary();
        let body_html = actions::markdown::render_string(&post.body);
        let reading_minutes = post.reading_minutes();
        let featured_image_url = post
            .featured_media
            .try_loaded()
            .and_then(Option::as_ref)
            .map(Media::public_url);

        Self {
            post,
            summary,
            body_html,
            reading_minutes,
            featured_image_url,
        }
    }
}

pub async fn index(
    Query(filters): Query<ApiPostFilters>,
) -> laravel::Result<Json<Paginator<ApiPostResource>>> {
    let mut query = Post::query()
        .filter(Post::is_live())
        .with((Post::author, Post::category, Post::featured_media, Post::tags));

    if let Some(ref term) = filters.q {
        query = query.filter(
            Post::title.contains(term)
                | Post::excerpt.contains(term)
                | Post::body.contains(term),
        );
    }

    if let Some(ref category_slug) = filters.category {
        query = query.has_where(Post::category, Category::slug.eq(category_slug));
    }

    if let Some(ref tag_slug) = filters.tag {
        query = query.has_where(Post::tags, Tag::slug.eq(tag_slug));
    }

    if let Some(featured) = filters.featured {
        query = query.filter(Post::is_featured.eq(featured));
    }

    let paginator = query
        .order_by(Post::published_at.desc())
        .order_by(Post::id.desc())
        .paginate(u64::from(filters.per_page))
        .await?
        .appends(&filters)
        .map(ApiPostResource::from_post);

    Ok(Json(paginator))
}

pub async fn show(mut post: Post) -> laravel::Result<Json<ApiPostResource>> {
    if !post.is_publicly_visible() {
        laravel::abort!(404, "Post not found.");
    }

    post.load((
        Post::author,
        Post::category,
        Post::featured_media,
        Post::tags,
        Post::comments.query(|c| c.filter(Comment::is_approved()).order_by(Comment::created_at)),
    ))
    .await?;

    Ok(Json(ApiPostResource::from_post(post)))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    payload: ValidRequest<CreatePostPayload>,
) -> laravel::Result<Created<ApiPostResource>> {
    ensure_write_token(payload.request()).await?;
    user.authorize(PostPolicy::create, ()).await?;

    let slug = actions::slugs::unique_post_slug(
        payload.slug.as_deref().unwrap_or(""),
        &payload.title,
        None,
    )
    .await?;

    let published_at = match payload.status {
        PostStatus::Published => Some(
            payload
                .published_at
                .unwrap_or_else(|| laravel::now().timestamp()),
        ),
        _ => payload.published_at,
    };

    let mut post = create!(Post {
        author: &user,
        category_id: payload.category_id,
        featured_media_id: payload.featured_media_id,
        title: &payload.title,
        slug: &slug,
        excerpt: payload.excerpt.as_deref(),
        body: &payload.body,
        status: payload.status,
        is_featured: payload.is_featured,
        seo_title: payload.seo_title.as_deref(),
        seo_description: payload.seo_description.as_deref(),
        published_at,
    })
    .await?;

    if !payload.tag_ids.is_empty() {
        post.tags().sync(&payload.tag_ids).await?;
    }

    post.load((Post::author, Post::category, Post::featured_media, Post::tags))
        .await?;

    if post.status == PostStatus::Published {
        actions::posts::emit_post_event("post.published", &post).await;
    }

    Ok(Created(ApiPostResource::from_post(post)))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut post: Post,
    payload: ValidRequest<UpdatePostPayload>,
) -> laravel::Result<Json<ApiPostResource>> {
    ensure_write_token(payload.request()).await?;
    user.authorize(PostPolicy::update, &post).await?;

    let was_published = post.status == PostStatus::Published;
    let (form, _) = payload.into_parts();

    update!(post { ..form }).await?;

    if post.status == PostStatus::Published && post.published_at.is_none() {
        update!(post {
            published_at: laravel::now(),
        })
        .await?;
    }

    post.load((Post::author, Post::category, Post::featured_media, Post::tags))
        .await?;

    let event_name = if !was_published && post.status == PostStatus::Published {
        "post.published"
    } else {
        "post.updated"
    };

    actions::posts::emit_post_event(event_name, &post).await;

    Ok(Json(ApiPostResource::from_post(post)))
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    post: Post,
    request: Request,
) -> laravel::Result<NoContent> {
    ensure_write_token(&request).await?;
    user.authorize(PostPolicy::delete, &post).await?;

    let post_id = post.id;
    let slug = post.slug.clone();
    let title = post.title.clone();

    post.delete().await?;

    let event = ContentChanged {
        event_name: "post.deleted".to_owned(),
        resource_type: "post".to_owned(),
        resource_id: post_id,
        payload: json!({
            "id": post_id,
            "slug": slug,
            "title": title,
        }),
    };

    if let Err(error) = event.dispatch().await {
        laravel::report(error);
    }

    Ok(NoContent)
}
