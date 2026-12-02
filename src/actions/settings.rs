use laravel::cache;
use laravel::model::{create, update};
use laravel::prelude::*;

use crate::models::{SiteSetting, SiteSettings};

pub const SETTINGS_CACHE_KEY: &str = "cms:site_settings";

pub async fn load() -> laravel::Result<SiteSettings> {
    cache::remember(SETTINGS_CACHE_KEY, 10.minutes(), async || {
        let rows = SiteSetting::all().await?;
        Ok(SiteSettings::from_rows(rows))
    })
    .await
}

pub async fn save(settings: &SiteSettings) -> laravel::Result<()> {
    let entries = [
        ("site_title", settings.site_title.clone(), "general"),
        ("site_tagline", settings.site_tagline.clone(), "general"),
        (
            "site_description",
            settings.site_description.clone(),
            "seo",
        ),
        (
            "posts_per_page",
            settings.posts_per_page.to_string(),
            "reading",
        ),
        (
            "comments_enabled",
            settings.comments_enabled.to_string(),
            "discussion",
        ),
        (
            "comments_require_moderation",
            settings.comments_require_moderation.to_string(),
            "discussion",
        ),
        ("footer_text", settings.footer_text.clone(), "appearance"),
        ("accent_color", settings.accent_color.clone(), "appearance"),
    ];

    for (key, value, group_name) in entries {
        if let Some(mut existing) =
            SiteSetting::first_where(SiteSetting::key.eq(key)).await?
        {
            update!(existing {
                value: Some(value),
                group_name,
            })
            .await?;
        } else {
            create!(SiteSetting {
                key,
                value: Some(value),
                group_name,
            })
            .await?;
        }
    }

    cache::forget(SETTINGS_CACHE_KEY).await?;

    Ok(())
}
