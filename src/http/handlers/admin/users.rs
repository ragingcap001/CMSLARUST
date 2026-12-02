use laravel::head::{self, Head};
use laravel::model::update;
use laravel::prelude::*;
use laravel::view::View;

use crate::models::{User, UserPolicy, UserRole};

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateUserRole {
    pub role: UserRole,
}

pub async fn index(Authenticated(actor): Authenticated<User>) -> laravel::Result<View> {
    actor.authorize(UserPolicy::manage_users, ()).await?;

    let users = User::query()
        .with_count((User::posts, User::pages))
        .order_by(User::created_at)
        .get()
        .await?;

    head::merge(Head::new().title("Team & Roles"));

    Ok(view("admin.users_index", data! { users }))
}

pub async fn update(
    Authenticated(actor): Authenticated<User>,
    mut user: User,
    Valid(form): Valid<UpdateUserRole>,
) -> laravel::Result<Redirect> {
    actor.authorize(UserPolicy::manage_users, ()).await?;

    update!(user {
        role: form.role,
    })
    .await?;

    Ok(redirect!(index).with(
        "status",
        format!("Updated {} to {}.", user.name, form.role.label()),
    ))
}

pub async fn destroy(
    Authenticated(actor): Authenticated<User>,
    user: User,
) -> laravel::Result<Redirect> {
    actor.authorize(UserPolicy::delete, &user).await?;

    user.delete().await?;

    Ok(redirect!(index).with("status", "User account deleted."))
}
