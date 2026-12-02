use laravel::auth::{Access, policy};
use laravel::db::Json as DbJson;
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::str;
use laravel::time::Timestamp;
use sha2::{Digest, Sha256};

use crate::models::User;

#[model]
pub struct ApiToken {
    pub id: i64,
    pub user_id: i64,
    pub name: String,
    #[serde(skip)]
    pub token_hash: String,
    pub abilities: DbJson<Vec<String>>,
    pub last_used_at: Option<Timestamp>,
    pub expires_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
}

impl ApiToken {
    pub fn generate_plain_and_hash() -> (String, String) {
        let plain = format!("cms_{}", str::random(40));
        let hash = Self::hash_token(&plain);
        (plain, hash)
    }

    pub fn hash_token(plain: &str) -> String {
        hex::encode(Sha256::digest(plain.as_bytes()))
    }

    pub fn is_expired(&self) -> bool {
        self.expires_at
            .as_ref()
            .is_some_and(|expires_at| expires_at.is_past())
    }

    pub fn allows(&self, ability: &str) -> bool {
        self.abilities
            .iter()
            .any(|item| item == "*" || item == ability)
    }
}

pub struct ApiTokenPolicy;

#[policy]
impl ApiTokenPolicy {
    pub fn create(_user: &User) -> bool {
        true
    }

    pub fn delete(user: &User, token: &ApiToken) -> Access {
        if user.is_admin() || user.id == token.user_id {
            Access::allow()
        } else {
            Access::deny("You may only revoke your own API tokens.")
        }
    }
}

#[factory(ApiToken)]
pub struct ApiTokenFactory;

impl ApiTokenFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<ApiToken> {
        let (_plain, token_hash) = ApiToken::generate_plain_and_hash();
        let abilities = DbJson(vec!["content:read".to_owned(), "content:write".to_owned()]);

        create!(ApiToken {
            user: User::factory(),
            name: format!("{} Key", fake.word().title()),
            token_hash,
            abilities,
        })
    }
}
