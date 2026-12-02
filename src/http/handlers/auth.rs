use laravel::auth::Auth;
use laravel::head::{self, Head, Robots};
use laravel::hash::Password;
use laravel::model::create;
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::validation::ValidRequest;
use laravel::view::View;

use crate::http::handlers::admin;
use crate::models::{User, UserRole};

#[laravel::input]
#[validate(anyone)]
pub struct LoginForm {
    #[transform(lowercase)]
    #[validate(required, email)]
    pub email: String,
    #[validate(required)]
    pub password: Password,
    #[serde(default)]
    pub remember: bool,
}

#[laravel::input]
#[validate(anyone)]
pub struct RegisterForm {
    #[validate(required, max_length(255))]
    pub name: String,
    #[transform(lowercase)]
    #[validate(required, email, unique(User::email))]
    pub email: String,
    #[validate(required, password, confirmed)]
    pub password: Password,
}

#[laravel::auth::page(login)]
pub async fn create() -> View {
    head::merge(Head::new().title("Sign In").robots(Robots::None));

    view("auth.login", ())
}

pub async fn store(auth: Auth<User>, login: ValidRequest<LoginForm>) -> laravel::Result<Redirect> {
    let limit = Limit::per_minute(5);
    let key = format!("login:{}|{}", login.email, login.request().ip());

    rate_limit::check(&key, limit).await??;

    if let Err(error) = auth
        .attempt(&login.email, &login.password)
        .remember(login.remember)
        .await
    {
        rate_limit::hit(&key, limit).await?;
        return Err(error);
    }

    rate_limit::clear(&key).await?;

    Ok(Redirect::intended(admin::dashboard::show, ()).with("status", "Welcome back to the Studio."))
}

pub async fn show_register() -> laravel::Result<View> {
    let is_first_user = User::query().count().await? == 0;

    head::merge(Head::new().title("Create Account").robots(Robots::None));

    Ok(view("auth.register", data! { is_first_user }))
}

pub async fn register(
    auth: Auth<User>,
    Valid(form): Valid<RegisterForm>,
) -> laravel::Result<Redirect> {
    let is_first_user = User::query().count().await? == 0;
    let role = if is_first_user {
        UserRole::Admin
    } else {
        UserRole::Author
    };

    let user = create!(User {
        name: &form.name,
        email: &form.email,
        role,
        email_verified_at: laravel::now(),
        password: &form.password,
    })
    .await?;

    auth.login(&user).await?;

    let banner = if is_first_user {
        "Administrator account created. Welcome to CMSLARUST Studio!"
    } else {
        "Author account created. You can now draft and manage your articles."
    };

    Ok(redirect!(admin::dashboard::show).with("status", banner))
}

pub async fn destroy(auth: Auth<User>) -> laravel::Result<Redirect> {
    auth.logout().await?;

    Ok(Redirect::to("/").with("status", "You have been signed out."))
}
