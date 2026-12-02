use laravel::auth::Auth;
use laravel::model::create;
use laravel::prelude::*;
use serde_json::json;

use crate::actions;
use crate::events::ContentChanged;
use crate::http::handlers::public::articles;
use crate::models::{Comment, CommentStatus, Post, User};

#[laravel::input]
#[validate(anyone)]
pub struct StoreComment {
    #[validate(required, max_length(120))]
    pub author_name: String,
    #[transform(lowercase)]
    #[validate(required, email, max_length(255))]
    pub author_email: String,
    #[validate(required, min_length(3), max_length(3000))]
    pub body: String,
}

pub async fn store(
    auth: Auth<User>,
    post: Post,
    Valid(input): Valid<StoreComment>,
) -> laravel::Result<Redirect> {
    if !post.is_publicly_visible() {
        laravel::abort!(404);
    }

    let settings = actions::settings::load().await?;
    if !settings.comments_enabled {
        laravel::abort!(403, "Comments are currently closed.");
    }

    let signed_in_user = auth.user().await?;
    let auto_approve = !settings.comments_require_moderation
        || signed_in_user
            .as_ref()
            .is_some_and(User::is_editor_or_admin);

    let status = if auto_approve {
        CommentStatus::Approved
    } else {
        CommentStatus::Pending
    };

    let comment = create!(Comment {
        post_id: post.id,
        user_id: signed_in_user.as_ref().map(|u| u.id),
        author_name: &input.author_name,
        author_email: &input.author_email,
        body: &input.body,
        status,
    })
    .await?;

    if status == CommentStatus::Approved {
        let event = ContentChanged {
            event_name: "comment.approved".to_owned(),
            resource_type: "comment".to_owned(),
            resource_id: comment.id,
            payload: json!({
                "id": comment.id,
                "post_id": post.id,
                "post_slug": post.slug,
                "author_name": comment.author_name,
                "body": comment.body,
            }),
        };

        if let Err(error) = event.dispatch().await {
            laravel::report(error);
        }
    }

    let message = if auto_approve {
        "Your comment has been published."
    } else {
        "Thank you! Your comment has been submitted and is awaiting moderation."
    };

    Ok(redirect!(articles::show, &post)
        .with_fragment("comments")
        .with("status", message))
}
