use laravel::auth::{Access, policy};
use laravel::model::{Faker, HasMany, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;

use crate::models::{Post, User};

#[model]
pub struct Category {
    pub id: i64,
    pub name: String,
    pub slug: String,
    pub description: Option<String>,
    #[default]
    pub sort_order: i32,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub posts: HasMany<Post>,
}

pub struct CategoryPolicy;

#[policy]
impl CategoryPolicy {
    pub fn create(user: &User) -> Access {
        if user.is_editor_or_admin() {
            Access::allow()
        } else {
            Access::deny("Only editors and administrators may manage categories.")
        }
    }

    pub fn update(user: &User, _category: &Category) -> Access {
        Self::create(user)
    }

    pub fn delete(user: &User, _category: &Category) -> Access {
        Self::create(user)
    }
}

#[factory(Category)]
pub struct CategoryFactory;

impl CategoryFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Category> {
        let name = fake.words(2).title();
        let slug = format!("{}-{}", name.slug(), fake.unique().alphanumeric(4).to_lowercase());

        create!(Category {
            name,
            slug,
            description: fake.sentence(),
            sort_order: 0,
        })
    }
}
