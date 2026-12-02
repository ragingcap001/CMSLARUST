use laravel::prelude::*;
use laravel::str;
use serde_json::json;

use crate::http::handlers::admin::webhooks;
use crate::jobs::DeliverWebhook;
use crate::models::{User, WebhookEndpoint, WebhookPolicy};

pub async fn store(
    Authenticated(user): Authenticated<User>,
    webhook_endpoint: WebhookEndpoint,
) -> laravel::Result<Redirect> {
    user.authorize(WebhookPolicy::manage, ()).await?;

    DeliverWebhook {
        endpoint_id: webhook_endpoint.id,
        delivery_id: str::uuid7().to_string(),
        event_name: "cms.ping".to_owned(),
        resource_type: "webhook".to_owned(),
        resource_id: webhook_endpoint.id,
        payload: json!({
            "message": "Test ping dispatched from CMSLARUST Admin Studio.",
            "endpoint_name": webhook_endpoint.name,
        }),
    }
    .dispatch()
    .await?;

    Ok(redirect!(webhooks::index).with("status", "Test ping queued for delivery."))
}
