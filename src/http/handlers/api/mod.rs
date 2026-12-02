pub mod categories;
pub mod me;
pub mod pages;
pub mod posts;
pub mod site;
pub mod tags;

use laravel::prelude::*;

use crate::models::ApiToken;

pub async fn ensure_write_token(request: &Request) -> laravel::Result<()> {
    let Some(plain) = request.bearer_token() else {
        return Ok(());
    };

    let hash = ApiToken::hash_token(plain);
    if let Some(token) = ApiToken::first_where(ApiToken::token_hash.eq(hash)).await?
        && !token.allows("content:write")
    {
        laravel::abort!(
            403,
            "This API token does not have the `content:write` ability."
        );
    }

    Ok(())
}
