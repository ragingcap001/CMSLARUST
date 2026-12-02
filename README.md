# CMSLARUST — Hybrid Full-Stack + Headless CMS on Laravel Rust

**CMSLARUST** is a production-grade **Hybrid Full-Stack + Headless Content Management System** built with **[Laravel for Rust](https://laravel.com/rust)** (`laravel-rust 0.1`, Axum, Tokio), **Server-Rendered MiniJinja Views + Tailwind CSS v4**, and **MySQL / MariaDB**.

A single compiled Rust binary powers:
1. **Public Editorial Publication** — Fast server-rendered HTML views, GitHub-Flavored Markdown (GFM) rendering, featured hero stories, category & tag archives, static pages (`default`, `landing`, `full_width` templates), moderated reader comments, SEO/OpenGraph `<head>` tags, and an Atom 1.0 syndication feed (`/feed.xml`).
2. **Role-Based Editorial Studio (`/admin`)** — Policy-enforced workspace for **Administrators**, **Editors**, and **Authors** covering post authoring, scheduled publication, static pages, taxonomies, public-disk media uploads, comment moderation, site settings, API tokens, and webhook endpoints.
3. **Headless JSON REST API (`/api/v1/...`) & Queued Webhooks** — Stateless public & SHA-256 Bearer-authenticated REST endpoints plus background `DeliverWebhook` jobs signed with `HMAC-SHA256` (`x-cms-signature-256`).

---

## Architecture & Directory Layout

```text
├── Cargo.toml                  # Rust dependencies (`laravel-rust` with `database-mysql`)
├── database/
│   ├── migrations/             # 14 forward-only schema migrations (MySQL / MariaDB ready)
│   └── seeders/mod.rs          # Demo editorial team, posts, categories, tags, comments & pages
├── resources/
│   ├── css/app.css             # Tailwind CSS v4 theme + `.cms-prose` editorial typography
│   ├── js/app.ts               # Progressive enhancements (slug auto-sync, copy buttons, word counter)
│   └── views/                  # MiniJinja layouts, macros, public views, auth, Studio & error pages
├── src/
│   ├── actions/                # GFM Markdown renderer, collision-free slugs, cached settings, post publishing
│   ├── config/                 # MySQL database config (`src/config/database.rs`), CORS (`api/*`), services
│   ├── console/                # `cms:create-admin` CLI command & per-minute scheduled post publisher
│   ├── events/ & listeners/    # `ContentChanged` event -> bulk webhook job dispatcher
│   ├── jobs/                   # `DeliverWebhook` queued job (HMAC-SHA256 signing + 5xx backoff)
│   ├── http/
│   │   ├── guards.rs           # Stateless `ApiTokens` Bearer guard (`Authorization: Bearer cms_...`)
│   │   ├── middleware/         # Shared view context (`site`, `nav_pages`, `current_user`) & Studio gate
│   │   └── handlers/           # `public/`, `auth.rs`, `admin/`, and `api/` handlers
│   ├── models/                 # Co-located `#[model]`, enums, `Head` conversions, `#[policy]`, `#[factory]`
│   └── routes/                 # `web.rs`, `api.rs` (`/api/v1`), and `channels.rs`
└── tests/                      # `#[laravel::test]` feature, RBAC, headless API, webhook & scheduler suites
```

---

## Role-Based Access Control

| Capability | Reader | Author | Editor | Admin |
| :--- | :---: | :---: | :---: | :---: |
| Read published articles, pages & Atom feed; post comments | Yes | Yes | Yes | Yes |
| Access Editorial Studio (`/admin`), upload media & issue personal API tokens | — | Yes | Yes | Yes |
| Create, edit & preview own draft/scheduled posts | — | Yes | Yes | Yes |
| Publish/unpublish any post, manage pages, categories, tags & moderate comments | — | — | Yes | Yes |
| Manage site settings, outbound webhooks & team member roles | — | — | — | Yes |

> **Bootstrap convenience:** If the `users` table is empty, the very first user who registers at `/register` is automatically granted the `Admin` role. You can also create or promote an administrator at any time via the CLI command below.

---

## Getting Started

### Prerequisites

- **Rust** `1.99+` (as required by [Laravel for Rust](https://laravel.com/rust/docs/installation))
- **Node.js** `22+` and `npm`
- **MySQL 8.0+** or **MariaDB 10.11+**

### 1. Configure Environment & MySQL Database

```bash
cp .env.example .env
```

Create your MySQL database and ensure `DB_CONNECTION` and `DATABASE_URL` in `.env` match your local server:

```ini
DB_CONNECTION=mysql
DATABASE_URL=mysql://root:secret@127.0.0.1:3306/cmslarust
```

Generate a fresh application key if needed:

```bash
cargo run -- key:generate
```

### 2. Install Frontend Dependencies & Build Tailwind Assets

```bash
npm install
npm run build
```

### 3. Run Migrations & Seed Demo Content

```bash
cargo run -- migrate
cargo run -- db:seed
```

Seeded accounts (password: `password`):
- `admin@cmslarust.test` (`Admin`)
- `editor@cmslarust.test` (`Editor`)
- `author@cmslarust.test` (`Author`)

Or create a custom administrator via the built-in CLI command:

```bash
cargo run -- cms:create-admin --email="admin@example.com" --name="Site Admin" --password="super-secret-password"
```

### 4. Start the Server, Queue Worker & Scheduler

```bash
# HTTP server (http://localhost:8000)
cargo run -- serve

# Background queue worker for outbound webhook deliveries
cargo run -- queue:work --queue=webhooks,default

# Per-minute scheduler for due scheduled posts
cargo run -- schedule:work
```

During frontend development, run Vite with hot reload alongside `cargo run -- serve`:

```bash
npm run dev
```

---

## Headless REST API (`/api/v1`)

### Public Read Endpoints

| Method | Endpoint | Description |
| :--- | :--- | :--- |
| `GET` | `/api/v1/site` | Site settings, navigation pages, category counts, and framework version |
| `GET` | `/api/v1/posts` | Paginated live posts (`?q=`, `?category=`, `?tag=`, `?featured=true`, `?per_page=12`) |
| `GET` | `/api/v1/posts/{slug}` | Single post with rendered `body_html`, reading time, media, tags & approved comments |
| `GET` | `/api/v1/pages` | All published static pages |
| `GET` | `/api/v1/pages/{slug}` | Single published static page with rendered `body_html` |
| `GET` | `/api/v1/categories` | Categories ordered by `sort_order` with live `posts_count` |
| `GET` | `/api/v1/tags` | Tags ordered alphabetically with live `posts_count` |

### Authenticated Endpoints (`Authorization: Bearer cms_...`)

Issue a personal token in **Studio → API Tokens** (`/admin/api-tokens`). Tokens with the `content:write` ability can create, update, and delete content:

| Method | Endpoint | Description |
| :--- | :--- | :--- |
| `GET` | `/api/v1/me` | Authenticated token owner profile |
| `POST` | `/api/v1/posts` | Create a draft, scheduled, or published post |
| `PATCH` | `/api/v1/posts/{id}` | Partial update (`Sometimes<T>` fields) on a post |
| `DELETE` | `/api/v1/posts/{id}` | Delete a post (`204 No Content`) |
| `POST` | `/api/v1/pages` | Create a static page |
| `PATCH` | `/api/v1/pages/{id}` | Partial update on a static page |
| `DELETE` | `/api/v1/pages/{id}` | Delete a static page (`204 No Content`) |

---

## Outbound Webhooks & Signature Verification

Register webhook endpoints in **Studio → Webhooks** (`/admin/webhooks`) for any combination of:
- `post.published`, `post.updated`, `post.deleted`
- `page.published`, `page.updated`, `page.deleted`
- `comment.approved`
- `media.uploaded`

Each `POST` delivery includes:
- `x-cms-event`: Event name (e.g. `post.published` or `cms.ping`)
- `x-cms-delivery`: UUIDv7 delivery identifier
- `x-cms-signature-256`: `sha256=<hex_hmac_sha256(secret, raw_json_body)>`

---

## Verification & Testing

```bash
# TypeScript & Prettier checks + production Vite bundle
npm run check
npm run build

# Rust test suite (Public CMS, Admin Studio RBAC, Headless API, Webhooks & Scheduled Publishing)
cargo test
```
