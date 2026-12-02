use laravel::head::{self, Head};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::validation::invalid;
use laravel::view::View;
use serde::Serialize;
use serde_json::json;

use crate::actions;
use crate::events::ContentChanged;
use crate::models::{Category, Media, Post, PostPolicy, PostStatus, Tag, User};

#[laravel::query]
#[derive(Serialize)]
pub struct AdminPostFilters {
    pub q: Option<String>,
    pub status: Option<PostStatus>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct PostForm {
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
    pub published_at: Option<String>,
    #[serde(default)]
    #[validate(bail, max_items(30), each(exists(Tag::id)))]
    pub tag_ids: Vec<i64>,
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<AdminPostFilters>,
) -> laravel::Result<View> {
    let mut query = Post::query().with((Post::author, Post::category, Post::tags));

    if !user.is_editor_or_admin() {
        query = query.filter(Post::user_id.eq(user.id));
    }

    if let Some(status) = filters.status {
        query = query.filter(Post::status.eq(status));
    }

    if let Some(ref term) = filters.q {
        query = query.filter(Post::title.contains(term) | Post::slug.contains(term));
    }

    let posts = query
        .order_by(Post::updated_at.desc())
        .order_by(Post::id.desc())
        .paginate(15)
        .await?
        .appends(&filters);

    head::merge(Head::new().title("Posts"));

    Ok(view("admin.posts_index", data! { posts, filters }))
}

pub async fn create(Authenticated(user): Authenticated<User>) -> laravel::Result<View> {
    user.authorize(PostPolicy::create, ()).await?;

    let categories = Category::query()
        .order_by(Category::sort_order)
        .order_by(Category::name)
        .get()
        .await?;
    let all_tags = Tag::query().order_by(Tag::name).get().await?;
    let media_items = Media::query()
        .order_by(Media::created_at.desc())
        .limit(40)
        .get()
        .await?;

    head::merge(Head::new().title("New Post"));

    Ok(view(
        "admin.posts_form",
        data! {
            post => None::<Post>,
            selected_tag_ids => Vec::<i64>::new(),
            categories,
            all_tags,
            media_items,
        },
    ))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<PostForm>,
) -> laravel::Result<Redirect> {
    user.authorize(PostPolicy::create, ()).await?;

    let slug = actions::slugs::unique_post_slug(
        form.slug.as_deref().unwrap_or(""),
        &form.title,
        None,
    )
    .await?;

    let published_at = resolve_published_at(form.status, form.published_at.as_deref(), None)?;

    let post = create!(Post {
        author: &user,
        category_id: form.category_id,
        featured_media_id: form.featured_media_id,
        title: &form.title,
        slug: &slug,
        excerpt: form.excerpt.as_deref(),
        body: &form.body,
        status: form.status,
        is_featured: form.is_featured,
        seo_title: form.seo_title.as_deref(),
        seo_description: form.seo_description.as_deref(),
        published_at,
    })
    .await?;

    if !form.tag_ids.is_empty() {
        post.tags().sync(&form.tag_ids).await?;
    }

    if post.status == PostStatus::Published {
        actions::posts::emit_post_event("post.published", &post).await;
    }

    Ok(redirect!(edit, &post).with("status", "Post created."))
}

pub async fn edit(
    Authenticated(user): Authenticated<User>,
    mut post: Post,
) -> laravel::Result<View> {
    user.authorize(PostPolicy::update, &post).await?;

    post.load(Post::tags).await?;
    let selected_tag_ids: Vec<i64> = post.tags.iter().map(|tag| tag.id).collect();

    let categories = Category::query()
        .order_by(Category::sort_order)
        .order_by(Category::name)
        .get()
        .await?;
    let all_tags = Tag::query().order_by(Tag::name).get().await?;
    let media_items = Media::query()
        .order_by(Media::created_at.desc())
        .limit(40)
        .get()
        .await?;

    head::merge(Head::new().title(format!("Edit: {}", post.title)));

    Ok(view(
        "admin.posts_form",
        data! {
            post => Some(post),
            selected_tag_ids,
            categories,
            all_tags,
            media_items,
        },
    ))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut post: Post,
    Valid(form): Valid<PostForm>,
) -> laravel::Result<Redirect> {
    user.authorize(PostPolicy::update, &post).await?;

    let was_published = post.status == PostStatus::Published;

    let slug = actions::slugs::unique_post_slug(
        form.slug.as_deref().unwrap_or(&post.slug),
        &form.title,
        Some(post.id),
    )
    .await?;

    let published_at =
        resolve_published_at(form.status, form.published_at.as_deref(), post.published_at)?;

    update!(post {
        category_id: form.category_id,
        featured_media_id: form.featured_media_id,
        title: &form.title,
        slug: &slug,
        excerpt: form.excerpt.as_deref(),
        body: &form.body,
        status: form.status,
        is_featured: form.is_featured,
        seo_title: form.seo_title.as_deref(),
        seo_description: form.seo_description.as_deref(),
        published_at,
    })
    .await?;

    post.tags().sync(&form.tag_ids).await?;

    let event_name = if !was_published && post.status == PostStatus::Published {
        "post.published"
    } else {
        "post.updated"
    };

    actions::posts::emit_post_event(event_name, &post).await;

    Ok(redirect!(edit, &post).with("status", "Post saved."))
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    post: Post,
) -> laravel::Result<Redirect> {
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

    Ok(redirect!(index).with("status", "Post deleted."))
}

fn resolve_published_at(
    status: PostStatus,
    submitted: Option<&str>,
    existing: Option<Timestamp>,
) -> laravel::Result<Option<Timestamp>> {
    let parsed = match submitted.map(str::trim).filter(|s| !s.is_empty()) {
        Some(raw) => Some(parse_datetime_input(raw)?),
        None => None,
    };

    match status {
        PostStatus::Published => {
            Ok(parsed.or(existing).or_else(|| Some(laravel::now().timestamp())))
        }
        PostStatus::Scheduled => match parsed.or(existing) {
            Some(ts) => Ok(Some(ts)),
            None => invalid!(published_at => "Select a future publication date and time for scheduled posts."),
        },
        PostStatus::Draft | PostStatus::Archived => Ok(parsed.or(existing)),
    }
}

fn parse_datetime_input(raw: &str) -> laravel::Result<Timestamp> {
    if let Ok(ts) = raw.parse::<Timestamp>() {
        return Ok(ts);
    }

    if let Ok(ts) = format!("{raw}:00Z").parse::<Timestamp>() {
        return Ok(ts);
    }

    if let Ok(ts) = format!("{raw}Z").parse::<Timestamp>() {
        return Ok(ts);
    }

    invalid!(published_at => "Enter a valid UTC date and time (e.g. 2026-12-03T09:30).")
}
