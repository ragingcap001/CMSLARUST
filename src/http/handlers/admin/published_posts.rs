use laravel::prelude::*;

use crate::actions;
use crate::models::{Post, PostPolicy, User};

pub async fn store(
    Authenticated(user): Authenticated<User>,
    post: Post,
) -> laravel::Result<Redirect> {
    user.authorize(PostPolicy::publish, &post).await?;

    actions::posts::publish(post).await?;

    Ok(Redirect::back().with("status", "Post published."))
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    post: Post,
) -> laravel::Result<Redirect> {
    user.authorize(PostPolicy::publish, &post).await?;

    actions::posts::unpublish(post).await?;

    Ok(Redirect::back().with("status", "Post reverted to draft."))
}
