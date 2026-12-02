use laravel::db::Json as DbJson;
use laravel::head::{self, Head};
use laravel::model::create;
use laravel::prelude::*;
use laravel::view::View;

use crate::models::{ApiToken, ApiTokenPolicy, User};

#[laravel::input]
#[validate(authenticated)]
pub struct StoreApiToken {
    #[validate(required, max_length(120))]
    pub name: String,
    #[serde(default)]
    pub can_write: bool,
    pub expires_in_days: Option<u32>,
}

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<View> {
    let mut query = ApiToken::query().with(ApiToken::user);
    if !user.is_admin() {
        query = query.filter(ApiToken::user_id.eq(user.id));
    }

    let tokens = query.order_by(ApiToken::created_at.desc()).get().await?;

    head::merge(Head::new().title("API Tokens"));

    Ok(view("admin.api_tokens_index", data! { tokens }))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<StoreApiToken>,
) -> laravel::Result<Redirect> {
    user.authorize(ApiTokenPolicy::create, ()).await?;

    let (plain_token, token_hash) = ApiToken::generate_plain_and_hash();

    let mut abilities = vec!["content:read".to_owned()];
    if form.can_write {
        abilities.push("content:write".to_owned());
    }

    let expires_at = form
        .expires_in_days
        .filter(|days| *days > 0)
        .map(|days| laravel::now().plus(i64::from(days).days()).timestamp());

    create!(ApiToken {
        user: &user,
        name: &form.name,
        token_hash: &token_hash,
        abilities: DbJson(abilities),
        expires_at,
    })
    .await?;

    Ok(redirect!(index)
        .with("status", "API token created. Copy it now — it will not be shown again.")
        .with("created_api_token", plain_token))
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    api_token: ApiToken,
) -> laravel::Result<Redirect> {
    user.authorize(ApiTokenPolicy::delete, &api_token).await?;

    api_token.delete().await?;

    Ok(redirect!(index).with("status", "API token revoked."))
}
