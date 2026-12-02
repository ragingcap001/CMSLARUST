use std::collections::BTreeMap;

use laravel::model::model;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

#[model]
pub struct SiteSetting {
    pub id: i64,
    pub key: String,
    pub value: Option<String>,
    #[default]
    pub group_name: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SiteSettings {
    pub site_title: String,
    pub site_tagline: String,
    pub site_description: String,
    pub posts_per_page: u32,
    pub comments_enabled: bool,
    pub comments_require_moderation: bool,
    pub footer_text: String,
    pub accent_color: String,
}

impl Default for SiteSettings {
    fn default() -> Self {
        Self {
            site_title: "CMSLARUST".into(),
            site_tagline: "Editorial & Headless Publishing on Laravel for Rust".into(),
            site_description: "A fast, compile-time safe full-stack and headless CMS powered by Laravel for Rust.".into(),
            posts_per_page: 9,
            comments_enabled: true,
            comments_require_moderation: true,
            footer_text: "Powered by CMSLARUST · Built on Laravel for Rust".into(),
            accent_color: "#e11d48".into(),
        }
    }
}

impl SiteSettings {
    pub fn from_rows(rows: Vec<SiteSetting>) -> Self {
        let map: BTreeMap<String, String> = rows
            .into_iter()
            .filter_map(|row| row.value.map(|val| (row.key, val)))
            .collect();

        let defaults = Self::default();

        Self {
            site_title: map
                .get("site_title")
                .filter(|v| !v.is_empty())
                .cloned()
                .unwrap_or(defaults.site_title),
            site_tagline: map
                .get("site_tagline")
                .cloned()
                .unwrap_or(defaults.site_tagline),
            site_description: map
                .get("site_description")
                .cloned()
                .unwrap_or(defaults.site_description),
            posts_per_page: map
                .get("posts_per_page")
                .and_then(|v| v.parse::<u32>().ok())
                .map(|n| n.clamp(3, 50))
                .unwrap_or(defaults.posts_per_page),
            comments_enabled: map
                .get("comments_enabled")
                .map(|v| matches!(v.as_str(), "1" | "true" | "yes" | "on"))
                .unwrap_or(defaults.comments_enabled),
            comments_require_moderation: map
                .get("comments_require_moderation")
                .map(|v| matches!(v.as_str(), "1" | "true" | "yes" | "on"))
                .unwrap_or(defaults.comments_require_moderation),
            footer_text: map
                .get("footer_text")
                .cloned()
                .unwrap_or(defaults.footer_text),
            accent_color: map
                .get("accent_color")
                .filter(|v| !v.is_empty())
                .cloned()
                .unwrap_or(defaults.accent_color),
        }
    }
}
