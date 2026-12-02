use laravel::auth::{Access, policy};
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::prelude::Str;
use laravel::time::Timestamp;

use crate::models::User;

#[model(table = "media")]
pub struct Media {
    pub id: i64,
    pub user_id: i64,
    pub title: String,
    pub alt_text: Option<String>,
    #[default]
    pub disk: String,
    pub path: String,
    pub original_name: String,
    pub mime_type: String,
    #[default]
    pub size_bytes: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to(foreign_key = "user_id")]
    pub uploader: BelongsTo<User>,
}

impl Media {
    pub fn public_url(&self) -> String {
        format!("/storage/{}", self.path.trim_start_matches('/'))
    }

    pub fn is_image(&self) -> bool {
        self.mime_type.starts_with("image/")
    }

    pub fn human_size(&self) -> String {
        const KB: f64 = 1024.0;
        const MB: f64 = KB * 1024.0;
        let bytes = self.size_bytes as f64;

        if bytes >= MB {
            format!("{:.1} MB", bytes / MB)
        } else if bytes >= KB {
            format!("{:.1} KB", bytes / KB)
        } else {
            format!("{} B", self.size_bytes)
        }
    }
}

pub struct MediaPolicy;

#[policy]
impl MediaPolicy {
    pub fn create(_user: &User) -> bool {
        true
    }

    pub fn update(user: &User, media: &Media) -> Access {
        if user.is_editor_or_admin() || user.id == media.user_id {
            Access::allow()
        } else {
            Access::deny("You may only modify media files that you uploaded.")
        }
    }

    pub fn delete(user: &User, media: &Media) -> Access {
        Self::update(user, media)
    }
}

#[factory(Media)]
pub struct MediaFactory;

impl MediaFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Media> {
        let filename = format!("{}.png", fake.unique().slug());

        create!(Media {
            uploader: User::factory(),
            title: fake.words(3).title(),
            alt_text: fake.sentence(),
            disk: "public",
            path: format!("media/{filename}"),
            original_name: filename,
            mime_type: "image/png",
            size_bytes: 48_512,
        })
    }
}
