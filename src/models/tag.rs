use laravel::auth::{Access, policy};
use laravel::model::{BelongsToMany, Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;

use crate::models::{Post, User};

#[model]
pub struct Tag {
    pub id: i64,
    pub name: String,
    pub slug: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to_many]
    pub posts: BelongsToMany<Post>,
}

pub struct TagPolicy;

#[policy]
impl TagPolicy {
    pub fn create(user: &User) -> Access {
        if user.is_editor_or_admin() {
            Access::allow()
        } else {
            Access::deny("Only editors and administrators may manage tags.")
        }
    }

    pub fn update(user: &User, _tag: &Tag) -> Access {
        Self::create(user)
    }

    pub fn delete(user: &User, _tag: &Tag) -> Access {
        Self::create(user)
    }
}

#[factory(Tag)]
pub struct TagFactory;

impl TagFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Tag> {
        let name = fake.word().title();
        let slug = format!("{}-{}", name.slug(), fake.unique().alphanumeric(4).to_lowercase());

        create!(Tag { name, slug })
    }
}
