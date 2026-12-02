use laravel::console::{Console, command};
use laravel::model::{create, update};
use laravel::prelude::*;

use crate::models::{User, UserRole};

/// Create or promote a CMS administrator account.
#[command("cms:create-admin")]
pub async fn create_admin(
    /// Display name for the administrator.
    #[arg(long, default_value = "CMS Administrator")]
    name: String,
    /// Email address used to sign in.
    #[arg(long)]
    email: String,
    /// Plain-text password to hash and assign.
    #[arg(long)]
    password: String,
    console: &mut Console,
) -> laravel::Result<()> {
    let normalized_email = email.trim().to_lowercase();

    if let Some(mut existing) = User::first_where(User::email.eq(&normalized_email)).await? {
        update!(existing {
            name: &name,
            role: UserRole::Admin,
            password: password.as_str(),
        })
        .await?;

        console.success(format!(
            "Updated existing account `{normalized_email}` to Administrator."
        ));

        return Ok(());
    }

    create!(User {
        name: &name,
        email: &normalized_email,
        role: UserRole::Admin,
        email_verified_at: laravel::now(),
        password: password.as_str(),
    })
    .await?;

    console.success(format!(
        "Created Administrator account `{normalized_email}`."
    ));

    Ok(())
}
