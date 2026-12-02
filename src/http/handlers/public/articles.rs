use laravel::auth::Auth;
use laravel::head::schema::BlogPosting;
use laravel::head::{self, Head, OgImage};
use laravel::model::update;
use laravel::prelude::*;
use laravel::view::View;
use serde::Serialize;

use crate::actions;
use crate::models::{Category, Comment, Post, PostPolicy, Tag, User};

#[laravel::query]
#[derive(Serialize)]
pub struct ArticleFilters {
    pub q: Option<String>,
    pub category: Option<String>,
    pub tag: Option<String>,
}

pub async fn index(Query(filters): Query<ArticleFilters>) -> laravel::Result<View> {
    let settings = actions::settings::load().await?;

    let mut query = Post::query()
        .filter(Post::is_live())
        .with((Post::author, Post::category, Post::featured_media, Post::tags))
        .with_count(Post::comments.query(|c| c.filter(Comment::is_approved())));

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

    let posts = query
        .order_by(Post::published_at.desc())
        .order_by(Post::id.desc())
        .paginate(u64::from(settings.posts_per_page))
        .await?
        .appends(&filters);

    let categories = Category::query()
        .with_count(Category::posts.query(|p| p.filter(Post::is_live())))
        .order_by(Category::sort_order)
        .order_by(Category::name)
        .get()
        .await?;

    let tags = Tag::query()
        .with_count(Tag::posts.query(|p| p.filter(Post::is_live())))
        .order_by(Tag::name)
        .get()
        .await?;

    head::merge(
        Head::new()
            .title("Articles")
            .description("Browse all published articles, tutorials, and dispatches.")
            .paginated(&posts),
    );

    Ok(view(
        "public.articles_index",
        data! {
            posts,
            categories,
            tags,
            filters,
        },
    ))
}

pub async fn show(auth: Auth<User>, mut post: Post) -> laravel::Result<View> {
    auth.authorize(PostPolicy::view, &post).await?;

    if post.is_publicly_visible() {
        update!(post { views += 1 }).await?;
    }

    post.load((
        Post::author,
        Post::category,
        Post::featured_media,
        Post::tags,
        Post::comments.query(|comments| {
            comments
                .filter(Comment::is_approved())
                .order_by(Comment::created_at)
        }),
    ))
    .await?;

    let mut related_query = Post::query()
        .filter(Post::is_live() & Post::id.ne(post.id))
        .with((Post::author, Post::category, Post::featured_media));

    if let Some(category_id) = post.category_id {
        related_query = related_query.filter(Post::category_id.eq(category_id));
    }

    let related_posts = related_query
        .order_by(Post::published_at.desc())
        .limit(3)
        .get()
        .await?;

    let body_html = actions::markdown::render_html(&post.body);
    let reading_minutes = post.reading_minutes();
    let is_preview = !post.is_publicly_visible();

    head::merge(&post);

    if let Some(ref media) = *post.featured_media {
        let mut og = OgImage::new(media.public_url());
        if let Some(ref alt) = media.alt_text {
            og = og.alt(alt);
        }
        head::merge(Head::new().og_image(og));
    }

    if !is_preview {
        head::merge(
            Head::new().schema(
                BlogPosting::new()
                    .headline(&post.title)
                    .description(post.summary()),
            ),
        );
    }

    Ok(view(
        "public.article_show",
        data! {
            post,
            related_posts,
            reading_minutes,
            is_preview,
        },
    )
    .with_html("body_html", body_html))
}
