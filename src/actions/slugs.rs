use laravel::prelude::*;

use crate::models::{Category, CmsPage, Post, Tag};

pub fn normalize_slug(raw: &str, fallback_title: &str) -> String {
    let source = if raw.trim().is_empty() {
        fallback_title
    } else {
        raw
    };

    let candidate = source.ascii().slug();

    if candidate.is_empty() {
        "untitled".to_owned()
    } else {
        candidate
    }
}

pub async fn unique_post_slug(
    raw: &str,
    fallback_title: &str,
    ignore_id: Option<i64>,
) -> laravel::Result<String> {
    let base = normalize_slug(raw, fallback_title);
    let mut candidate = base.clone();
    let mut suffix = 2_u32;

    loop {
        let mut query = Post::query().filter(Post::slug.eq(&candidate));
        if let Some(id) = ignore_id {
            query = query.filter(Post::id.ne(id));
        }

        if !query.exists().await? {
            return Ok(candidate);
        }

        candidate = format!("{base}-{suffix}");
        suffix += 1;
    }
}

pub async fn unique_page_slug(
    raw: &str,
    fallback_title: &str,
    ignore_id: Option<i64>,
) -> laravel::Result<String> {
    let base = normalize_slug(raw, fallback_title);
    let mut candidate = base.clone();
    let mut suffix = 2_u32;

    loop {
        let mut query = CmsPage::query().filter(CmsPage::slug.eq(&candidate));
        if let Some(id) = ignore_id {
            query = query.filter(CmsPage::id.ne(id));
        }

        if !query.exists().await? {
            return Ok(candidate);
        }

        candidate = format!("{base}-{suffix}");
        suffix += 1;
    }
}

pub async fn unique_category_slug(
    raw: &str,
    fallback_title: &str,
    ignore_id: Option<i64>,
) -> laravel::Result<String> {
    let base = normalize_slug(raw, fallback_title);
    let mut candidate = base.clone();
    let mut suffix = 2_u32;

    loop {
        let mut query = Category::query().filter(Category::slug.eq(&candidate));
        if let Some(id) = ignore_id {
            query = query.filter(Category::id.ne(id));
        }

        if !query.exists().await? {
            return Ok(candidate);
        }

        candidate = format!("{base}-{suffix}");
        suffix += 1;
    }
}

pub async fn unique_tag_slug(
    raw: &str,
    fallback_title: &str,
    ignore_id: Option<i64>,
) -> laravel::Result<String> {
    let base = normalize_slug(raw, fallback_title);
    let mut candidate = base.clone();
    let mut suffix = 2_u32;

    loop {
        let mut query = Tag::query().filter(Tag::slug.eq(&candidate));
        if let Some(id) = ignore_id {
            query = query.filter(Tag::id.ne(id));
        }

        if !query.exists().await? {
            return Ok(candidate);
        }

        candidate = format!("{base}-{suffix}");
        suffix += 1;
    }
}
