use laravel::head::{self, Head};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::view::View;

use crate::actions;
use crate::models::{Category, CategoryPolicy, User};

#[laravel::input]
#[validate(authenticated)]
pub struct CategoryForm {
    #[validate(required, max_length(120))]
    pub name: String,
    #[validate(max_length(140))]
    pub slug: Option<String>,
    #[validate(max_length(500))]
    pub description: Option<String>,
    #[serde(default)]
    pub sort_order: i32,
}

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<View> {
    user.authorize(CategoryPolicy::create, ()).await?;

    let categories = Category::query()
        .with_count(Category::posts)
        .order_by(Category::sort_order)
        .order_by(Category::name)
        .get()
        .await?;

    head::merge(Head::new().title("Categories"));

    Ok(view(
        "admin.categories_index",
        data! {
            categories,
            editing => None::<Category>,
        },
    ))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<CategoryForm>,
) -> laravel::Result<Redirect> {
    user.authorize(CategoryPolicy::create, ()).await?;

    let slug = actions::slugs::unique_category_slug(
        form.slug.as_deref().unwrap_or(""),
        &form.name,
        None,
    )
    .await?;

    create!(Category {
        name: &form.name,
        slug: &slug,
        description: form.description.as_deref(),
        sort_order: form.sort_order,
    })
    .await?;

    Ok(redirect!(index).with("status", "Category created."))
}

pub async fn edit(
    Authenticated(user): Authenticated<User>,
    category: Category,
) -> laravel::Result<View> {
    user.authorize(CategoryPolicy::update, &category).await?;

    let categories = Category::query()
        .with_count(Category::posts)
        .order_by(Category::sort_order)
        .order_by(Category::name)
        .get()
        .await?;

    head::merge(Head::new().title(format!("Edit Category: {}", category.name)));

    Ok(view(
        "admin.categories_index",
        data! {
            categories,
            editing => Some(category),
        },
    ))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut category: Category,
    Valid(form): Valid<CategoryForm>,
) -> laravel::Result<Redirect> {
    user.authorize(CategoryPolicy::update, &category).await?;

    let slug = actions::slugs::unique_category_slug(
        form.slug.as_deref().unwrap_or(&category.slug),
        &form.name,
        Some(category.id),
    )
    .await?;

    update!(category {
        name: &form.name,
        slug: &slug,
        description: form.description.as_deref(),
        sort_order: form.sort_order,
    })
    .await?;

    Ok(redirect!(index).with("status", "Category updated."))
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    category: Category,
) -> laravel::Result<Redirect> {
    user.authorize(CategoryPolicy::delete, &category).await?;

    category.delete().await?;

    Ok(redirect!(index).with("status", "Category deleted."))
}
