use laravel::auth::{Access, policy};
use laravel::db::Condition;
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{Post, User};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum CommentStatus {
    #[default]
    Pending,
    Approved,
    Spam,
}

impl CommentStatus {
    pub fn label(self) -> &'static str {
        match self {
            Self::Pending => "Pending",
            Self::Approved => "Approved",
            Self::Spam => "Spam",
        }
    }
}

#[model]
pub struct Comment {
    pub id: i64,
    pub post_id: i64,
    pub user_id: Option<i64>,
    pub author_name: String,
    pub author_email: String,
    pub body: String,
    #[default]
    pub status: CommentStatus,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub post: BelongsTo<Post>,
    #[belongs_to]
    pub user: BelongsTo<Option<User>>,
}

impl Comment {
    pub fn is_approved() -> Condition {
        Comment::status.eq(CommentStatus::Approved)
    }
}

pub struct CommentPolicy;

#[policy]
impl CommentPolicy {
    pub fn moderate(user: &User) -> Access {
        if user.is_editor_or_admin() {
            Access::allow()
        } else {
            Access::deny("Only editors and administrators may moderate comments.")
        }
    }

    pub fn delete(user: &User, _comment: &Comment) -> Access {
        Self::moderate(user)
    }
}

#[factory(Comment)]
pub struct CommentFactory;

impl CommentFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Comment> {
        create!(Comment {
            post: Post::factory(),
            author_name: fake.name(),
            author_email: fake.email(),
            body: fake.paragraph(),
            status: CommentStatus::Pending,
        })
    }

    pub fn approved(self) -> Self {
        self.state(|comment, _| comment.status(CommentStatus::Approved))
    }

    pub fn spam(self) -> Self {
        self.state(|comment, _| comment.status(CommentStatus::Spam))
    }
}
