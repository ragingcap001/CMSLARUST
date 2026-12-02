use laravel::db::Json as DbJson;
use laravel::head::{self, Head};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::invalid;
use laravel::view::View;
use serde::Serialize;

use crate::models::{
    SUPPORTED_WEBHOOK_EVENTS, User, WebhookEndpoint, WebhookPolicy,
};

#[laravel::input]
#[validate(authenticated)]
pub struct StoreWebhook {
    #[validate(required, max_length(120))]
    pub name: String,
    #[validate(required, url, max_length(500))]
    pub url: String,
    #[serde(default)]
    pub events: Vec<String>,
    #[serde(default)]
    pub is_active: bool,
}

#[laravel::input]
#[validate(authenticated)]
pub struct ToggleWebhook {
    #[serde(default)]
    pub is_active: bool,
}

#[derive(Serialize)]
struct WebhookViewItem {
    id: i64,
    name: String,
    url: String,
    secret_preview: String,
    events: Vec<String>,
    is_active: bool,
    last_triggered_at: Option<laravel::time::Timestamp>,
    last_status_code: Option<i32>,
}

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<View> {
    user.authorize(WebhookPolicy::manage, ()).await?;

    let endpoints = WebhookEndpoint::query()
        .order_by(WebhookEndpoint::created_at.desc())
        .get()
        .await?;

    let webhooks: Vec<WebhookViewItem> = endpoints
        .into_iter()
        .map(|endpoint| WebhookViewItem {
            id: endpoint.id,
            name: endpoint.name,
            url: endpoint.url,
            secret_preview: endpoint.secret.mask('*', 10..),
            events: endpoint.events.0,
            is_active: endpoint.is_active,
            last_triggered_at: endpoint.last_triggered_at,
            last_status_code: endpoint.last_status_code,
        })
        .collect();

    head::merge(Head::new().title("Webhooks"));

    Ok(view(
        "admin.webhooks_index",
        data! {
            webhooks,
            supported_events => SUPPORTED_WEBHOOK_EVENTS,
        },
    ))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<StoreWebhook>,
) -> laravel::Result<Redirect> {
    user.authorize(WebhookPolicy::manage, ()).await?;

    let selected: Vec<String> = form
        .events
        .into_iter()
        .filter(|event| SUPPORTED_WEBHOOK_EVENTS.contains(&event.as_str()))
        .collect();

    if selected.is_empty() {
        invalid!(events => "Select at least one content event for this webhook.");
    }

    let secret = WebhookEndpoint::generate_secret();

    create!(WebhookEndpoint {
        name: &form.name,
        url: &form.url,
        secret: &secret,
        events: DbJson(selected),
        is_active: form.is_active,
    })
    .await?;

    Ok(redirect!(index)
        .with("status", "Webhook endpoint registered.")
        .with("created_webhook_secret", secret))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut webhook_endpoint: WebhookEndpoint,
    Valid(form): Valid<ToggleWebhook>,
) -> laravel::Result<Redirect> {
    user.authorize(WebhookPolicy::manage, ()).await?;

    update!(webhook_endpoint {
        is_active: form.is_active,
    })
    .await?;

    let state = if form.is_active { "enabled" } else { "paused" };

    Ok(redirect!(index).with("status", format!("Webhook endpoint {state}.")))
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    webhook_endpoint: WebhookEndpoint,
) -> laravel::Result<Redirect> {
    user.authorize(WebhookPolicy::manage, ()).await?;

    webhook_endpoint.delete().await?;

    Ok(redirect!(index).with("status", "Webhook endpoint removed."))
}
