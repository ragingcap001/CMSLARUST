use laravel::head::{self, Head};
use laravel::http::UploadedFile;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::storage;
use laravel::view::View;
use serde_json::json;

use crate::events::ContentChanged;
use crate::models::{Media, MediaPolicy, User};

#[laravel::input]
#[validate(authenticated)]
pub struct UploadMedia {
    #[validate(
        required,
        extensions("png", "jpg", "jpeg", "webp", "gif", "svg", "pdf"),
        max_kilobytes(10240)
    )]
    pub file: UploadedFile,
    #[validate(max_length(255))]
    pub title: Option<String>,
    #[validate(max_length(255))]
    pub alt_text: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateMedia {
    #[validate(required, max_length(255))]
    pub title: String,
    #[validate(max_length(255))]
    pub alt_text: Option<String>,
}

pub async fn index(_user: Authenticated<User>) -> laravel::Result<View> {
    let media_items = Media::query()
        .with(Media::uploader)
        .order_by(Media::created_at.desc())
        .order_by(Media::id.desc())
        .paginate(16)
        .await?;

    head::merge(Head::new().title("Media Library"));

    Ok(view("admin.media_index", data! { media_items }))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<UploadMedia>,
) -> laravel::Result<Redirect> {
    user.authorize(MediaPolicy::create, ()).await?;

    let original_name = form.file.client_name().to_owned();
    let size_bytes = i64::try_from(form.file.size()).unwrap_or(i64::MAX);
    let mime_type = form
        .file
        .content_type()
        .unwrap_or("application/octet-stream")
        .to_owned();

    let default_title = original_name
        .before_last(".")
        .replace(['-', '_'], " ")
        .squish();

    let title = form
        .title
        .filter(|t| !t.trim().is_empty())
        .unwrap_or_else(|| {
            if default_title.is_empty() {
                "Uploaded Asset".to_owned()
            } else {
                default_title
            }
        });

    let stored_path = form.file.store("media").disk("public").await?;

    let media = create!(Media {
        uploader: &user,
        title: &title,
        alt_text: form.alt_text.as_deref(),
        disk: "public",
        path: &stored_path,
        original_name: &original_name,
        mime_type: &mime_type,
        size_bytes,
    })
    .await?;

    let event = ContentChanged {
        event_name: "media.uploaded".to_owned(),
        resource_type: "media".to_owned(),
        resource_id: media.id,
        payload: json!({
            "id": media.id,
            "title": media.title,
            "url": media.public_url(),
            "mime_type": media.mime_type,
            "size_bytes": media.size_bytes,
        }),
    };

    if let Err(error) = event.dispatch().await {
        laravel::report(error);
    }

    Ok(redirect!(index).with("status", "Media asset uploaded."))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut media: Media,
    Valid(form): Valid<UpdateMedia>,
) -> laravel::Result<Redirect> {
    user.authorize(MediaPolicy::update, &media).await?;

    update!(media {
        title: &form.title,
        alt_text: form.alt_text.as_deref(),
    })
    .await?;

    Ok(redirect!(index).with("status", "Media metadata updated."))
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    media: Media,
) -> laravel::Result<Redirect> {
    user.authorize(MediaPolicy::delete, &media).await?;

    storage::disk(&media.disk)?.delete(&media.path).await?;
    media.delete().await?;

    Ok(redirect!(index).with("status", "Media asset deleted."))
}
