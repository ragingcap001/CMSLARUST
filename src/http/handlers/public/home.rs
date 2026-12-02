use laravel::head::schema::WebSite;
use laravel::head::{self, Head};
use laravel::prelude::*;
use laravel::view::View;
use serde::Serialize;

use crate::actions;
use crate::models::{Category, Post, Tag};

#[laravel::query]
#[derive(Serialize)]
pub struct HomeFilters {
    pub q: Option<String>,
    pub fragment: Option<String>,
}

pub async fn show(Query(filters): Query<HomeFilters>) -> laravel::Result<View> {
    let settings = actions::settings::load().await?;

    let featured_post = if filters.q.is_none() {
        Post::query()
            .filter(Post::is_live() & Post::is_featured.eq(true))
            .with((Post::author, Post::category, Post::featured_media, Post::tags))
            .order_by(Post::published_at.desc())
            .order_by(Post::id.desc())
            .first()
            .await?
    } else {
        None
    };

    let mut feed_query = Post::query()
        .filter(Post::is_live())
        .with((Post::author, Post::category, Post::featured_media, Post::tags))
        .with_count(Post::comments.query(|c| c.filter(crate::models::Comment::is_approved())));

    if let Some(ref featured) = featured_post {
        feed_query = feed_query.filter(Post::id.ne(featured.id));
    }

    if let Some(ref term) = filters.q {
        feed_query = feed_query.filter(
            Post::title.contains(term)
                | Post::excerpt.contains(term)
                | Post::body.contains(term),
        );
    }

    let posts = feed_query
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
        .limit(18)
        .get()
        .await?;

    head::merge(
        Head::new()
            .exact_title(format!("{} — {}", settings.site_title, settings.site_tagline))
            .description(&settings.site_description)
            .paginated(&posts)
            .schema(WebSite::new().name(&settings.site_title)),
    );

    let is_partial = filters.fragment.as_deref() == Some("post_feed");

    Ok(view(
        "public.home",
        data! {
            featured_post,
            posts,
            categories,
            tags,
            search_query => filters.q,
        },
    )
    .fragment_if(is_partial, "post_feed"))
}
