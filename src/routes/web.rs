use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::head::{Head, Robots};
use laravel::http::middleware::PreventRequestForgery;
use laravel::prelude::*;

use crate::http::handlers::{admin, auth, public};
use crate::http::middleware::require_studio_access;

pub fn routes(route: &mut Router) {
    // Public blog, static pages, comments & syndication
    route.get("/", public::home::show);
    route.get("/articles", public::articles::index);
    route.get("/articles/{post:slug}", public::articles::show);
    route.post("/articles/{post:slug}/comments", public::comments::store);
    route.get("/categories/{category:slug}", public::categories::show);
    route.get("/tags/{tag:slug}", public::tags::show);
    route.get("/pages/{cms_page:slug}", public::pages::show);
    route.get("/feed.xml", public::feeds::atom);

    // Guest authentication
    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", auth::create);
        route.post("/login", auth::store);
        route.get("/register", auth::show_register);
        route.post("/register", auth::register);
    });

    // Session sign-out
    route
        .post("/logout", auth::destroy)
        .middleware(Authenticate);

    // Editorial Admin Studio
    route
        .with_head(Head::new().robots(Robots::None))
        .prefix("/admin")
        .middleware(Authenticate)
        .middleware(require_studio_access)
        .group(|route| {
            route.get("/", admin::dashboard::show);

            // Posts & publication state
            route.get("/posts", admin::posts::index);
            route.get("/posts/create", admin::posts::create);
            route.post("/posts", admin::posts::store);
            route.get("/posts/{post}/edit", admin::posts::edit);
            route.put("/posts/{post}", admin::posts::update);
            route.delete("/posts/{post}", admin::posts::destroy);
            route.post("/posts/{post}/publish", admin::published_posts::store);
            route.delete("/posts/{post}/publish", admin::published_posts::destroy);

            // Static pages
            route.get("/pages", admin::pages::index);
            route.get("/pages/create", admin::pages::create);
            route.post("/pages", admin::pages::store);
            route.get("/pages/{cms_page}/edit", admin::pages::edit);
            route.put("/pages/{cms_page}", admin::pages::update);
            route.delete("/pages/{cms_page}", admin::pages::destroy);

            // Taxonomies
            route.get("/categories", admin::categories::index);
            route.post("/categories", admin::categories::store);
            route.get("/categories/{category}/edit", admin::categories::edit);
            route.put("/categories/{category}", admin::categories::update);
            route.delete("/categories/{category}", admin::categories::destroy);

            route.get("/tags", admin::tags::index);
            route.post("/tags", admin::tags::store);
            route.delete("/tags/{tag}", admin::tags::destroy);

            // Media library
            route.get("/media", admin::media::index);
            route.post("/media", admin::media::store);
            route.put("/media/{media}", admin::media::update);
            route.delete("/media/{media}", admin::media::destroy);

            // Comments moderation
            route.get("/comments", admin::comments::index);
            route.patch("/comments/{comment}", admin::comments::update);
            route.delete("/comments/{comment}", admin::comments::destroy);

            // Site settings
            route.get("/settings", admin::settings::edit);
            route.put("/settings", admin::settings::update);

            // Outbound webhooks & test pings
            route.get("/webhooks", admin::webhooks::index);
            route.post("/webhooks", admin::webhooks::store);
            route.patch("/webhooks/{webhook_endpoint}", admin::webhooks::update);
            route.delete("/webhooks/{webhook_endpoint}", admin::webhooks::destroy);
            route.post(
                "/webhooks/{webhook_endpoint}/pings",
                admin::webhook_pings::store,
            );

            // Headless API tokens
            route.get("/api-tokens", admin::api_tokens::index);
            route.post("/api-tokens", admin::api_tokens::store);
            route.delete("/api-tokens/{api_token}", admin::api_tokens::destroy);

            // Team & role management
            route.get("/users", admin::users::index);
            route.patch("/users/{user}", admin::users::update);
            route.delete("/users/{user}", admin::users::destroy);
        });

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}
