use hmac::{Hmac, Mac};
use laravel::http::client;
use laravel::model::update;
use laravel::prelude::*;
use laravel::queue::{Queueable, job};
use serde_json::json;
use sha2::Sha256;
use thiserror::Error;

use crate::models::WebhookEndpoint;

type HmacSha256 = Hmac<Sha256>;

#[derive(Debug, Error)]
#[error("webhook endpoint {url} responded with server error status {status}")]
pub struct WebhookDeliveryError {
    pub url: String,
    pub status: u16,
}

#[derive(Queueable)]
pub struct DeliverWebhook {
    pub endpoint_id: i64,
    pub delivery_id: String,
    pub event_name: String,
    pub resource_type: String,
    pub resource_id: i64,
    pub payload: serde_json::Value,
}

#[job(
    queue = "webhooks",
    tries = 3,
    backoff = [10.seconds(), 1.minutes(), 5.minutes()],
    timeout = 30.seconds(),
    name = "cms.deliver_webhook",
)]
impl DeliverWebhook {
    pub async fn handle(self) -> laravel::Result<()> {
        let Some(mut endpoint) = WebhookEndpoint::find(self.endpoint_id).await? else {
            return Ok(());
        };

        if !endpoint.is_active {
            return Ok(());
        }

        let envelope = json!({
            "id": self.delivery_id,
            "event": self.event_name,
            "resource_type": self.resource_type,
            "resource_id": self.resource_id,
            "occurred_at": laravel::now(),
            "data": self.payload,
        });

        let body = serde_json::to_string(&envelope)?;
        let signature = sign_payload(&endpoint.secret, &body);

        let response = client::post(&endpoint.url)
            .headers([
                ("user-agent", "CMSLARUST-Webhooks/0.1"),
                ("x-cms-event", self.event_name.as_str()),
                ("x-cms-delivery", self.delivery_id.as_str()),
                ("x-cms-signature-256", signature.as_str()),
            ])
            .body(body, "application/json")
            .timeout(15.seconds())
            .await?;

        let status_code = response.status().as_u16();

        update!(endpoint {
            last_triggered_at: laravel::now(),
            last_status_code: i32::from(status_code),
        })
        .await?;

        if response.server_error() {
            return Err(WebhookDeliveryError {
                url: endpoint.url,
                status: status_code,
            }
            .into());
        }

        Ok(())
    }
}

pub fn sign_payload(secret: &str, body: &str) -> String {
    let mut mac =
        HmacSha256::new_from_slice(secret.as_bytes()).expect("HMAC accepts keys of any length");
    mac.update(body.as_bytes());
    let digest = hex::encode(mac.finalize().into_bytes());
    format!("sha256={digest}")
}
