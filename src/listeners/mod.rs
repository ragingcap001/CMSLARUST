use laravel::event::{Event, listener};
use laravel::queue;
use laravel::str;

use crate::events::ContentChanged;
use crate::jobs::DeliverWebhook;
use crate::models::WebhookEndpoint;

#[listener]
pub async fn dispatch_content_webhooks(event: Event<ContentChanged>) -> laravel::Result<()> {
    let endpoints = WebhookEndpoint::query()
        .filter(WebhookEndpoint::is_active.eq(true))
        .get()
        .await?;

    let matching_jobs: Vec<DeliverWebhook> = endpoints
        .into_iter()
        .filter(|endpoint| endpoint.subscribes_to(&event.event_name))
        .map(|endpoint| DeliverWebhook {
            endpoint_id: endpoint.id,
            delivery_id: str::uuid7().to_string(),
            event_name: event.event_name.clone(),
            resource_type: event.resource_type.clone(),
            resource_id: event.resource_id,
            payload: event.payload.clone(),
        })
        .collect();

    if !matching_jobs.is_empty() {
        queue::bulk(matching_jobs).on_queue("webhooks").await?;
    }

    Ok(())
}
