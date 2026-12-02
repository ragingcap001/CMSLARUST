use laravel::head::{self, Head};
use laravel::model::update;
use laravel::prelude::*;
use laravel::view::View;
use serde::Serialize;
use serde_json::json;

use crate::events::ContentChanged;
use crate::models::{Comment, CommentPolicy, CommentStatus, User};

#[laravel::query]
#[derive(Serialize)]
pub struct CommentFilters {
    pub status: Option<CommentStatus>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct ModerateComment {
    pub status: CommentStatus,
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<CommentFilters>,
) -> laravel::Result<View> {
    user.authorize(CommentPolicy::moderate, ()).await?;

    let mut query = Comment::query().with(Comment::post);

    if let Some(status) = filters.status {
        query = query.filter(Comment::status.eq(status));
    }

    let comments = query
        .order_by(Comment::created_at.desc())
        .order_by(Comment::id.desc())
        .paginate(20)
        .await?
        .appends(&filters);

    let counts = data! {
        pending => Comment::query().filter(Comment::status.eq(CommentStatus::Pending)).count().await?,
        approved => Comment::query().filter(Comment::status.eq(CommentStatus::Approved)).count().await?,
        spam => Comment::query().filter(Comment::status.eq(CommentStatus::Spam)).count().await?,
    };

    head::merge(Head::new().title("Comments"));

    Ok(view(
        "admin.comments_index",
        data! {
            comments,
            filters,
            counts,
        },
    ))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut comment: Comment,
    Valid(form): Valid<ModerateComment>,
) -> laravel::Result<Redirect> {
    user.authorize(CommentPolicy::moderate, ()).await?;

    let was_approved = comment.status == CommentStatus::Approved;

    update!(comment {
        status: form.status,
    })
    .await?;

    if !was_approved && comment.status == CommentStatus::Approved {
        let event = ContentChanged {
            event_name: "comment.approved".to_owned(),
            resource_type: "comment".to_owned(),
            resource_id: comment.id,
            payload: json!({
                "id": comment.id,
                "post_id": comment.post_id,
                "author_name": comment.author_name,
                "body": comment.body,
            }),
        };

        if let Err(error) = event.dispatch().await {
            laravel::report(error);
        }
    }

    Ok(Redirect::back().with(
        "status",
        format!("Comment marked as {}.", form.status.label()),
    ))
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    comment: Comment,
) -> laravel::Result<Redirect> {
    user.authorize(CommentPolicy::delete, &comment).await?;

    comment.delete().await?;

    Ok(Redirect::back().with("status", "Comment deleted."))
}
