mod create_admin;

use laravel::schedule::{self, Schedule};
use laravel::time::ToSpan;

use crate::actions;

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule
        .call(publish_scheduled_content)
        .name("cms-publish-scheduled-posts")
        .every_minute()
        .without_overlapping_for(5.minutes());
}

pub async fn publish_scheduled_content() -> laravel::Result<()> {
    actions::posts::publish_due_scheduled().await?;
    Ok(())
}
