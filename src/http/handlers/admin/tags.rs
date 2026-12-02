use laravel::head::{self, Head};
use laravel::model::create;
use laravel::prelude::*;
use laravel::view::View;

use crate::actions;
use crate::models::{Tag, TagPolicy, User};

#[laravel::input]
#[validate(authenticated)]
pub struct StoreTag {
    #[validate(required, max_length(80))]
    pub name: String,
    #[validate(max_length(100))]
    pub slug: Option<String>,
}

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<View> {
    user.authorize(TagPolicy::create, ()).await?;

    let tags = Tag::query()
        .with_count(Tag::posts)
        .order_by(Tag::name)
        .get()
        .await?;

    head::merge(Head::new().title("Tags"));

    Ok(view("admin.tags_index", data! { tags }))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<StoreTag>,
) -> laravel::Result<Redirect> {
    user.authorize(TagPolicy::create, ()).await?;

    let slug = actions::slugs::unique_tag_slug(
        form.slug.as_deref().unwrap_or(""),
        &form.name,
        None,
    )
    .await?;

    create!(Tag {
        name: &form.name,
        slug: &slug,
    })
    .await?;

    Ok(redirect!(index).with("status", "Tag created."))
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    tag: Tag,
) -> laravel::Result<Redirect> {
    user.authorize(TagPolicy::delete, &tag).await?;

    tag.delete().await?;

    Ok(redirect!(index).with("status", "Tag deleted."))
}
