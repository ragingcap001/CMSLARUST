# CMSLARUST — Laravel for Rust Application

This is a Hybrid Full-Stack + Headless Content Management System built on Laravel for Rust (`laravel-rust 0.1`), using server-rendered MiniJinja HTML views (`resources/views/`), Tailwind CSS v4 + TypeScript (`resources/css/`, `resources/js/`), and MySQL / MariaDB (`database-mysql`).

## Project Layout

- `src/app.rs` — Application configuration (`Application::configure()`), migrations, session auth, `/api/v1` routing prefix, and shared web view middleware.
- `src/routes/` — Route definitions (`web.rs`, `api.rs`, `channels.rs`).
- `src/http/guards.rs` — Stateless `ApiTokens` `RequestGuard` for `Authorization: Bearer cms_...` requests.
- `src/http/middleware/` — Shared view context (`share_cms_context`) and Studio authorization (`require_studio_access`).
- `src/http/handlers/` — Request handlers organized by surface (`public/`, `auth.rs`, `admin/`, `api/`).
- `src/models/` — Co-located `#[model]` structs, enums, `Head` conversions, `#[policy]` authorization rules, and `#[factory]` builders.
- `src/actions/` — Reusable domain logic (GFM Markdown rendering, collision-free slug generation, cached site settings, post publishing).
- `src/events/`, `src/listeners/`, `src/jobs/` — `ContentChanged` event, bulk webhook listener, and `DeliverWebhook` HMAC-SHA256 queued job.
- `src/console/` — `cms:create-admin` CLI command and per-minute scheduled post publisher.
- `src/config/` — Application configuration (`database.rs`, `cors.rs`, `services.rs`).
- `database/migrations/` & `database/seeders/` — Forward-only schema migrations and demo content seeder.
- `resources/views/` — Server-rendered MiniJinja layouts, UI macros, public blog/page/feed templates, Studio views, and custom error pages.
- `tests/` — Feature and subsystem tests (`#[laravel::test]`).

## Commands

- Run tests: `cargo test` (filter by name, e.g. `cargo test headless_api`)
- Run app commands: `laravel <command>` (e.g. `laravel route:list`, `laravel migrate`, `laravel db:seed`, `laravel cms:create-admin`), or `cargo run -- <command>` if the `laravel` CLI is not installed
- Lint Rust: `cargo clippy --all-targets`
- Format Rust: `cargo fmt`
- Typecheck frontend: `npm run types:check`
- Lint/format frontend: `npm run check` / `npm run check:fix`
- Build frontend assets: `npm run build`

## Conventions

- Check the installed framework docs first. Never guess Laravel for Rust APIs from Laravel PHP or other Rust frameworks—use the `writing-laravel-rust-apps` skill to locate and read the exact Markdown docs for the installed `laravel-rust` version.
- Check sibling files before adding new code and match the application's existing patterns. Be disciplined about creating new folders—organize cleanly by domain, keep a model's factory and policy in the same file as the model, and group small sets of events or listeners together rather than splitting every type into its own file.
- Keep handlers lean and resource-oriented, using standard CRUD actions (`index`, `show`, `create`, `store`, `edit`, `update`, `destroy`). When an operation doesn't fit those verbs, create a focused sub-resource handler module (such as `published_posts` or `webhook_pings`) rather than adding custom verb functions to an existing resource.
- In MiniJinja templates (`resources/views/`), reference route handlers with unambiguous module paths (e.g. `public::articles::show`, `admin::posts::edit`, `auth::create`) so `public::*`, `admin::*`, and `api::*` handlers never collide.
- Write expressive, direct, idiomatic Rust. Favor clear domain names, short cohesive functions, and shallow structure over layers of indirection.
- Keep tests straightforward and focused on app behavior. Write HTTP feature tests (`app.get`, `app.post`, etc.) with subsystem fakes (`queue::fake`, `client::fake`, etc.), and test jobs, listeners, and scheduled logic directly in their own test files.

## Skills

Load the relevant skill under `.agents/skills/` when working on these areas:

- `writing-laravel-rust-apps` — Locating version-matched framework docs, application structure, resource handlers, action functions, and Rust style.
- `database-and-models` — Models, typed queries, relationships, forward-only migrations, schema builder, and factories.
- `validation-and-input` — Typed request bodies (`Valid<T>`), query structs (`Query<T>`), authorization hooks, and custom rules.
- `auth-and-authorization` — Session/request authentication, auth pages, `#[policy]` structs, and permission checks.
- `queues-and-workflows` — Queued jobs, durable workflows, events, listeners, and scheduled tasks.
- `testing-laravel-rust-apps` — Writing feature tests, database/factory/seeder setup, faking subsystems, and testing jobs and scheduled code directly.
- `inertia-frontend` — Inertia v3 + React + TypeScript reference (note: this app uses server-rendered MiniJinja views in `resources/views/`).
