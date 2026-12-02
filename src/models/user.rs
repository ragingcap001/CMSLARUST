use laravel::auth::{Access, Authenticatable, RememberToken, policy};
use laravel::hash::PasswordHash;
use laravel::model::{Faker, HasMany, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{ApiToken, CmsPage, Media, Post};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum UserRole {
    Admin,
    Editor,
    #[default]
    Author,
}

impl UserRole {
    pub fn is_admin(self) -> bool {
        matches!(self, Self::Admin)
    }

    pub fn is_editor_or_admin(self) -> bool {
        matches!(self, Self::Admin | Self::Editor)
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Admin => "Administrator",
            Self::Editor => "Editor",
            Self::Author => "Author",
        }
    }
}

#[model]
#[derive(Authenticatable)]
pub struct User {
    pub id: i64,
    pub name: String,
    pub email: String,
    #[default]
    pub role: UserRole,
    pub bio: Option<String>,
    pub email_verified_at: Option<Timestamp>,
    #[serde(skip)]
    pub password: PasswordHash,
    #[serde(skip)]
    pub remember_token: Option<RememberToken>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub posts: HasMany<Post>,
    #[has_many]
    pub pages: HasMany<CmsPage>,
    #[has_many]
    pub media_items: HasMany<Media>,
    #[has_many]
    pub api_tokens: HasMany<ApiToken>,
}

impl User {
    pub fn is_admin(&self) -> bool {
        self.role.is_admin()
    }

    pub fn is_editor_or_admin(&self) -> bool {
        self.role.is_editor_or_admin()
    }
}

pub struct UserPolicy;

#[policy]
impl UserPolicy {
    pub fn access_studio(user: &User) -> bool {
        matches!(
            user.role,
            UserRole::Admin | UserRole::Editor | UserRole::Author
        )
    }

    pub fn manage_users(user: &User) -> Access {
        if user.is_admin() {
            Access::allow()
        } else {
            Access::deny("Only administrators may manage user accounts.")
        }
    }

    pub fn manage_settings(user: &User) -> Access {
        if user.is_admin() {
            Access::allow()
        } else {
            Access::deny("Only administrators may modify site settings.")
        }
    }

    pub fn delete(actor: &User, target: &User) -> Access {
        if !actor.is_admin() {
            return Access::deny("Only administrators may delete user accounts.");
        }

        if actor.id == target.id {
            return Access::deny("You cannot delete your own active account.");
        }

        Access::allow()
    }
}

#[factory(User)]
pub struct UserFactory;

impl UserFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<User> {
        create!(User {
            name: fake.name(),
            email: fake.unique().email(),
            role: UserRole::Author,
            bio: fake.sentence(),
            email_verified_at: laravel::now(),
            password: "password",
        })
    }

    pub fn admin(self) -> Self {
        self.state(|user, _| user.role(UserRole::Admin))
    }

    pub fn editor(self) -> Self {
        self.state(|user, _| user.role(UserRole::Editor))
    }

    pub fn author(self) -> Self {
        self.state(|user, _| user.role(UserRole::Author))
    }

    pub fn unverified(self) -> Self {
        self.state(|user, _| user.email_verified_at(None::<Timestamp>))
    }
}
