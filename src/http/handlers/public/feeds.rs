use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::view::View;
use serde::Serialize;

use crate::actions;
use crate::http::handlers::public::{articles, home};
use crate::models::Post;

#[derive(Serialize)]
struct AtomEntry {
    title: String,
    url: String,
    published_at: Timestamp,
    author_name: String,
    summary: String,
    content_html: String,
}

pub async fn atom() -> laravel::Result<View> {
    let site = actions::settings::load().await?;

    let rows = Post::query()
        .filter(Post::is_live())
        .with(Post::author)
        .order_by(Post::published_at.desc())
        .order_by(Post::id.desc())
        .limit(20)
        .get()
        .await?;

    let updated_at = rows
        .first()
        .and_then(|post| post.published_at)
        .unwrap_or_else(|| laravel::now().timestamp());

    let feed_url = route!(atom)?;
    let home_url = route!(home::show)?;

    let mut posts = Vec::with_capacity(rows.len());
    for post in rows {
        let url = route!(articles::show, &post)?;
        let published_at = post
            .published_at
            .unwrap_or_else(|| laravel::now().timestamp());
        let summary = post.summary();
        let content_html = actions::markdown::render_string(&post.body);

        posts.push(AtomEntry {
            title: post.title,
            url,
            published_at,
            author_name: post.author.name.clone(),
            summary,
            content_html,
        });
    }

    Ok(view(
        "public.feed_atom",
        data! {
            site,
            posts,
            updated_at,
            feed_url,
            home_url,
        },
    )
    .with_header("content-type", "application/atom+xml; charset=utf-8"))
}
