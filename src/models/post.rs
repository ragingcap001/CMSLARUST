use laravel::auth::{Access, policy};
use laravel::db::Condition;
use laravel::head::{Head, OgType};
use laravel::model::{BelongsTo, BelongsToMany, Faker, HasMany, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{Category, Comment, Media, Tag, User};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum PostStatus {
    #[default]
    Draft,
    Scheduled,
    Published,
    Archived,
}

impl PostStatus {
    pub fn label(self) -> &'static str {
        match self {
            Self::Draft => "Draft",
            Self::Scheduled => "Scheduled",
            Self::Published => "Published",
            Self::Archived => "Archived",
        }
    }
}

#[model]
pub struct Post {
    pub id: i64,
    pub user_id: i64,
    pub category_id: Option<i64>,
    pub featured_media_id: Option<i64>,
    pub title: String,
    pub slug: String,
    pub excerpt: Option<String>,
    pub body: String,
    #[default]
    pub status: PostStatus,
    #[default]
    pub is_featured: bool,
    pub seo_title: Option<String>,
    pub seo_description: Option<String>,
    #[default]
    pub views: i64,
    pub published_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to(foreign_key = "user_id")]
    pub author: BelongsTo<User>,
    #[belongs_to]
    pub category: BelongsTo<Option<Category>>,
    #[belongs_to(foreign_key = "featured_media_id")]
    pub featured_media: BelongsTo<Option<Media>>,
    #[belongs_to_many]
    pub tags: BelongsToMany<Tag>,
    #[has_many]
    pub comments: HasMany<Comment>,
}

impl Post {
    pub fn is_live() -> Condition {
        Post::status.eq(PostStatus::Published)
            & Post::published_at.is_not_null()
            & !Post::published_at.is_future()
    }

    pub fn due_for_publish() -> Condition {
        Post::status.eq(PostStatus::Scheduled)
            & Post::published_at.is_not_null()
            & !Post::published_at.is_future()
    }

    pub fn is_publicly_visible(&self) -> bool {
        self.status == PostStatus::Published
            && self
                .published_at
                .as_ref()
                .is_some_and(|published_at| !published_at.is_future())
    }

    pub fn summary(&self) -> String {
        match &self.excerpt {
            Some(excerpt) if !excerpt.trim().is_empty() => excerpt.clone(),
            _ => self.body.squish().limit(180),
        }
    }

    pub fn reading_minutes(&self) -> usize {
        let words = self.body.word_count();
        words.div_ceil(200).max(1)
    }
}

impl From<&Post> for Head {
    fn from(post: &Post) -> Self {
        let title = post.seo_title.as_deref().unwrap_or(&post.title);
        let summary = post
            .seo_description
            .clone()
            .unwrap_or_else(|| post.summary());

        let mut head = Head::new()
            .title(title)
            .description(summary)
            .og_type(OgType::Article);

        if !post.is_publicly_visible() {
            head = head.hidden_from_robots();
        }

        head
    }
}

pub struct PostPolicy;

#[policy]
impl PostPolicy {
    fn before(user: &User, _ability: &str) -> Option<bool> {
        user.is_editor_or_admin().then_some(true)
    }

    pub fn view(user: Option<&User>, post: &Post) -> Access {
        if post.is_publicly_visible() {
            return Access::allow();
        }

        if let Some(user) = user
            && (user.is_editor_or_admin() || user.id == post.user_id)
        {
            return Access::allow();
        }

        Access::deny_as_not_found()
    }

    pub fn create(_user: &User) -> bool {
        true
    }

    pub fn update(user: &User, post: &Post) -> Access {
        if user.id == post.user_id {
            Access::allow()
        } else {
            Access::deny("You may only edit posts that you authored.")
        }
    }

    pub fn delete(user: &User, post: &Post) -> Access {
        if user.id == post.user_id {
            Access::allow()
        } else {
            Access::deny("You may only delete posts that you authored.")
        }
    }

    pub fn publish(user: &User, post: &Post) -> Access {
        if user.id == post.user_id {
            Access::allow()
        } else {
            Access::deny("You are not authorized to publish this post.")
        }
    }
}

#[factory(Post)]
pub struct PostFactory;

impl PostFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Post> {
        let title = fake.sentence();
        let slug = format!(
            "{}-{}",
            title.slug(),
            fake.unique().alphanumeric(5).to_lowercase()
        );

        create!(Post {
            author: User::factory(),
            title,
            slug,
            excerpt: fake.sentence(),
            body: fake.paragraphs(4),
            status: PostStatus::Draft,
            is_featured: false,
            views: 0,
        })
    }

    pub fn published(self) -> Self {
        self.state(|post, _| {
            post.status(PostStatus::Published)
                .published_at(laravel::now().minus(1.hours()))
        })
    }

    pub fn scheduled(self) -> Self {
        self.state(|post, _| {
            post.status(PostStatus::Scheduled)
                .published_at(laravel::now().plus(24.hours()))
        })
    }

    pub fn featured(self) -> Self {
        self.state(|post, _| post.is_featured(true))
    }
}
