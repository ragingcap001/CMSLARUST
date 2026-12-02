use laravel::auth::Authenticate;
use laravel::prelude::*;

use crate::http::guards::ApiTokens;
use crate::http::handlers::api;

pub fn routes(route: &mut Router) {
    // Public headless read endpoints (/api/v1/...)
    route.get("/site", api::site::show);
    route.get("/posts", api::posts::index);
    route.get("/posts/{post:slug}", api::posts::show);
    route.get("/pages", api::pages::index);
    route.get("/pages/{cms_page:slug}", api::pages::show);
    route.get("/categories", api::categories::index);
    route.get("/tags", api::tags::index);

    // Bearer-authenticated headless endpoints (/api/v1/...)
    route.middleware(Authenticate::via::<ApiTokens>()).group(|route| {
        route.get("/me", api::me::show);
        route.post("/posts", api::posts::store);
        route.patch("/posts/{post}", api::posts::update);
        route.delete("/posts/{post}", api::posts::destroy);
        route.post("/pages", api::pages::store);
        route.patch("/pages/{cms_page}", api::pages::update);
        route.delete("/pages/{cms_page}", api::pages::destroy);
    });

    route.fallback(async || laravel::abort(404));
}
