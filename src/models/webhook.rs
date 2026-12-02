use laravel::auth::{Access, policy};
use laravel::db::Json as DbJson;
use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::str;
use laravel::time::Timestamp;

use crate::models::User;

pub const SUPPORTED_WEBHOOK_EVENTS: &[&str] = &[
    "post.published",
    "post.updated",
    "post.deleted",
    "page.published",
    "page.updated",
    "page.deleted",
    "comment.approved",
    "media.uploaded",
    "*",
];

#[model]
pub struct WebhookEndpoint {
    pub id: i64,
    pub name: String,
    pub url: String,
    #[serde(skip)]
    pub secret: String,
    pub events: DbJson<Vec<String>>,
    #[default]
    pub is_active: bool,
    pub last_triggered_at: Option<Timestamp>,
    pub last_status_code: Option<i32>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl WebhookEndpoint {
    pub fn generate_secret() -> String {
        format!("whsec_{}", str::random(32))
    }

    pub fn subscribes_to(&self, event_name: &str) -> bool {
        self.is_active
            && self
                .events
                .iter()
                .any(|item| item == "*" || item == event_name)
    }
}

pub struct WebhookPolicy;

#[policy]
impl WebhookPolicy {
    pub fn manage(user: &User) -> Access {
        if user.is_editor_or_admin() {
            Access::allow()
        } else {
            Access::deny("Only editors and administrators may manage webhook endpoints.")
        }
    }
}

#[factory(WebhookEndpoint)]
pub struct WebhookEndpointFactory;

impl WebhookEndpointFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<WebhookEndpoint> {
        let events = DbJson(vec![
            "post.published".to_owned(),
            "post.updated".to_owned(),
            "page.published".to_owned(),
        ]);

        create!(WebhookEndpoint {
            name: format!("{} Hook", fake.company()),
            url: fake.url(),
            secret: WebhookEndpoint::generate_secret(),
            events,
            is_active: true,
        })
    }
}
