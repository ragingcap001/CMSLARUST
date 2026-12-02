use laravel::db::seeder;
use laravel::hash::Password;
use laravel::model::create;
use laravel::prelude::*;

use crate::actions;
use crate::models::{
    Category, CmsPage, Comment, CommentStatus, PageStatus, Post, PostStatus, SiteSettings, Tag,
    User, UserRole,
};

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    actions::settings::save(&SiteSettings::default()).await?;

    let admin = create!(User {
        name: "Adaeze Okafor",
        email: "admin@cmslarust.test",
        email_verified_at: laravel::now(),
        password: Password::from("password"),
        role: UserRole::Admin,
        bio: "Chief Editor & Systems Architect",
    })
    .await?;

    let editor = create!(User {
        name: "Tunde Balogun",
        email: "editor@cmslarust.test",
        email_verified_at: laravel::now(),
        password: Password::from("password"),
        role: UserRole::Editor,
        bio: "Managing Editor covering Rust web infrastructure and developer tooling.",
    })
    .await?;

    let author = create!(User {
        name: "Clara Chen",
        email: "author@cmslarust.test",
        email_verified_at: laravel::now(),
        password: Password::from("password"),
        role: UserRole::Author,
        bio: "Staff Writer exploring headless architectures and edge publishing.",
    })
    .await?;

    let engineering = create!(Category {
        name: "Engineering",
        slug: "engineering",
        description: "Deep dives into Rust, Tokio, Axum, and database performance.",
        sort_order: 1,
    })
    .await?;

    let architecture = create!(Category {
        name: "Architecture",
        slug: "architecture",
        description: "Hybrid server-rendered & headless content platform patterns.",
        sort_order: 2,
    })
    .await?;

    let product = create!(Category {
        name: "Editorial Craft",
        slug: "editorial-craft",
        description: "Workflows, typography, syndication, and modern publishing.",
        sort_order: 3,
    })
    .await?;

    let rust_tag = create!(Tag {
        name: "Rust",
        slug: "rust",
    })
    .await?;
    let laravel_tag = create!(Tag {
        name: "Laravel Rust",
        slug: "laravel-rust",
    })
    .await?;
    let mysql_tag = create!(Tag {
        name: "MySQL",
        slug: "mysql",
    })
    .await?;
    let headless_tag = create!(Tag {
        name: "Headless API",
        slug: "headless-api",
    })
    .await?;
    let webhooks_tag = create!(Tag {
        name: "Webhooks",
        slug: "webhooks",
    })
    .await?;

    let hero_post = create!(Post {
        author: &admin,
        category: &architecture,
        title: "Why Hybrid Publishing Beats Purely Headless Stacks",
        slug: "why-hybrid-publishing-beats-purely-headless-stacks",
        excerpt: "Server-rendered HTML templates for instant first paint, paired with a typed /api/v1 REST layer and HMAC-signed webhooks for downstream apps.",
        body: "## The Best of Both Worlds\n\nTeams often feel forced to choose between classic server-rendered monoliths and decoupled headless APIs. With **Laravel Rust**, a single compiled binary delivers sub-millisecond MiniJinja HTML views alongside a stateless `/api/v1` JSON API.\n\n### Key Architectural Pillars\n\n- **Compile-time checked queries** backed by MySQL / MariaDB.\n- **Role-based Editorial Studio** with Admin, Editor, Author, and Reader policies.\n- **Queued HMAC-SHA256 webhooks** so mobile apps, search indexes, and CDN caches stay synchronized automatically.\n\n```rust\nlet posts = Post::query()\n    .filter(Post::is_live())\n    .with((Post::author, Post::category, Post::tags))\n    .paginate(12)\n    .await?;\n```\n\nWriters get an ergonomic Markdown studio, readers get zero-JS-required HTML, and external consumers get clean JSON endpoints.",
        status: PostStatus::Published,
        is_featured: true,
        views: 428,
        published_at: laravel::now().minus(3.days()),
    })
    .await?;
    hero_post
        .tags()
        .attach(&[rust_tag.id, laravel_tag.id, headless_tag.id])
        .await?;

    let second_post = create!(Post {
        author: &editor,
        category: &engineering,
        title: "Zero-Downtime Content Synchronization with Queued Webhooks",
        slug: "zero-downtime-content-synchronization-with-queued-webhooks",
        excerpt: "How CMSLARUST dispatches signed ContentChanged payloads over background worker queues with exponential retry.",
        body: "## Event-Driven Content Delivery\n\nWhenever an editor publishes an article, updates a static page, or approves a reader comment, CMSLARUST emits a `ContentChanged` event.\n\n1. Active `WebhookEndpoint` subscribers matching the event name are queried.\n2. `DeliverWebhook` jobs are pushed in bulk onto the `webhooks` queue.\n3. Every outbound HTTP `POST` carries an `x-cms-signature-256` HMAC-SHA256 header computed with the endpoint secret.\n\nDownstream consumers can verify authenticity in a handful of lines before invalidating edge caches.",
        status: PostStatus::Published,
        is_featured: false,
        views: 195,
        published_at: laravel::now().minus(1.days()),
    })
    .await?;
    second_post
        .tags()
        .attach(&[rust_tag.id, webhooks_tag.id, mysql_tag.id])
        .await?;

    let third_post = create!(Post {
        author: &author,
        category: &product,
        title: "Designing Calm Editorial Tools with Server-Rendered Views",
        slug: "designing-calm-editorial-tools-with-server-rendered-views",
        excerpt: "Fast server-rendered forms, automatic CSRF protection, and progressive Tailwind CSS typography keep writers focused on words.",
        body: "## Speed Is an Editorial Feature\n\nWhen every click responds in single-digit milliseconds, editors stay in flow. Server-rendered MiniJinja layouts eliminate client-side state drift while still supporting live Markdown previews, scheduled publishing, and instant media uploads.",
        status: PostStatus::Published,
        is_featured: false,
        views: 112,
        published_at: laravel::now().minus(6.hours()),
    })
    .await?;
    third_post
        .tags()
        .attach(&[laravel_tag.id])
        .await?;

    create!(Post {
        author: &author,
        category: &engineering,
        title: "Upcoming: Full-Text Indexing Strategies in MySQL 8.4",
        slug: "upcoming-full-text-indexing-strategies-in-mysql-8-4",
        excerpt: "Scheduled deep dive into composite indexes and natural-language search.",
        body: "## Scheduled Draft\n\nThis post is scheduled for automatic publication by the per-minute scheduler task.",
        status: PostStatus::Scheduled,
        is_featured: false,
        published_at: laravel::now().plus(2.days()),
    })
    .await?;

    create!(Comment {
        post: &hero_post,
        author_name: "Kemi Adeyemi",
        author_email: "kemi@example.com",
        body: "Having both server-rendered templates and `/api/v1` backed by the same Rust models and policies removes so much duplication.",
        status: CommentStatus::Approved,
    })
    .await?;

    create!(Comment {
        post: &hero_post,
        author_name: "Samir Patel",
        author_email: "samir@example.com",
        body: "Would love a follow-up benchmark comparing MySQL connection pooling under burst traffic!",
        status: CommentStatus::Pending,
    })
    .await?;

    create!(CmsPage {
        author: &admin,
        title: "About",
        slug: "about",
        summary: "Learn how CMSLARUST blends editorial craftsmanship with Rust performance.",
        body: "## About CMSLARUST\n\n**CMSLARUST** is an open-architecture Hybrid Full-Stack + Headless Content Management System built on [Laravel Rust](https://laravel.com/rust) and MySQL.\n\n### What's Inside\n\n- **Editorial Publication**: Rich Markdown articles, featured stories, categories, tags, reading-time metadata, Atom syndication (`/feed.xml`), and moderated reader discussions.\n- **Static Pages**: Flexible `default`, `landing`, and `full_width` page templates with header navigation ordering.\n- **Admin Studio**: Role-aware workspace for Administrators, Editors, and Authors.\n- **Headless API & Webhooks**: Versioned `/api/v1` REST endpoints with scoped SHA-256 Bearer tokens and HMAC-signed webhook delivery.",
        template: "default",
        status: PageStatus::Published,
        show_in_nav: true,
        nav_order: 1,
        published_at: laravel::now().minus(5.days()),
    })
    .await?;

    create!(CmsPage {
        author: &admin,
        title: "API & Webhooks",
        slug: "api-docs",
        summary: "Quick-start reference for consuming CMSLARUST as a headless content backend.",
        body: "## Headless REST API (`/api/v1`)\n\nEvery published post, page, category, and tag is available over stateless JSON endpoints:\n\n- `GET /api/v1/site` — Site metadata, navigation pages, and category counts\n- `GET /api/v1/posts` — Paginated live posts (`?q=`, `?category=`, `?tag=`, `?featured=true`)\n- `GET /api/v1/posts/{slug}` — Single post with rendered `body_html`, tags, media, and approved comments\n- `GET /api/v1/pages` & `GET /api/v1/pages/{slug}` — Published static pages\n- `GET /api/v1/categories` & `GET /api/v1/tags` — Taxonomies with live post counts\n\n### Authenticated Write Endpoints\n\nGenerate a `cms_...` token in **Studio → API Tokens** with the `content:write` ability and pass `Authorization: Bearer <token>`:\n\n- `GET /api/v1/me`\n- `POST /api/v1/posts`, `PATCH /api/v1/posts/{id}`, `DELETE /api/v1/posts/{id}`\n- `POST /api/v1/pages`, `PATCH /api/v1/pages/{id}`, `DELETE /api/v1/pages/{id}`",
        template: "full_width",
        status: PageStatus::Published,
        show_in_nav: true,
        nav_order: 2,
        published_at: laravel::now().minus(5.days()),
    })
    .await?;

    Ok(())
}
