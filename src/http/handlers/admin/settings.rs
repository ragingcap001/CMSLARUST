use laravel::head::{self, Head};
use laravel::prelude::*;
use laravel::view::View;

use crate::actions;
use crate::models::{SiteSettings, User, UserPolicy};

#[laravel::input]
#[validate(authenticated)]
pub struct SiteSettingsForm {
    #[validate(required, max_length(120))]
    pub site_title: String,
    #[validate(required, max_length(200))]
    pub site_tagline: String,
    #[validate(required, max_length(320))]
    pub site_description: String,
    #[validate(min_value(3), max_value(50))]
    pub posts_per_page: u32,
    #[serde(default)]
    pub comments_enabled: bool,
    #[serde(default)]
    pub comments_require_moderation: bool,
    #[validate(required, max_length(255))]
    pub footer_text: String,
    #[validate(required, max_length(16))]
    pub accent_color: String,
}

pub async fn edit(Authenticated(user): Authenticated<User>) -> laravel::Result<View> {
    user.authorize(UserPolicy::manage_settings, ()).await?;

    let settings = actions::settings::load().await?;

    head::merge(Head::new().title("Site Settings"));

    Ok(view("admin.settings_edit", data! { settings }))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<SiteSettingsForm>,
) -> laravel::Result<Redirect> {
    user.authorize(UserPolicy::manage_settings, ()).await?;

    let updated = SiteSettings {
        site_title: form.site_title,
        site_tagline: form.site_tagline,
        site_description: form.site_description,
        posts_per_page: form.posts_per_page,
        comments_enabled: form.comments_enabled,
        comments_require_moderation: form.comments_require_moderation,
        footer_text: form.footer_text,
        accent_color: form.accent_color,
    };

    actions::settings::save(&updated).await?;

    Ok(redirect!(edit).with("status", "Site settings saved."))
}
