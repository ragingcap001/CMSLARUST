use laravel::auth::{Access, policy};
use laravel::db::Condition;
use laravel::head::{Head, OgType};
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::User;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum PageStatus {
    #[default]
    Draft,
    Published,
}

#[model(table = "pages")]
pub struct CmsPage {
    pub id: i64,
    pub user_id: i64,
    pub title: String,
    pub slug: String,
    pub summary: Option<String>,
    pub body: String,
    #[default]
    pub template: String,
    #[default]
    pub status: PageStatus,
    #[default]
    pub show_in_nav: bool,
    #[default]
    pub nav_order: i32,
    pub seo_title: Option<String>,
    pub seo_description: Option<String>,
    pub published_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to(foreign_key = "user_id")]
    pub author: BelongsTo<User>,
}

impl CmsPage {
    pub fn is_live() -> Condition {
        CmsPage::status.eq(PageStatus::Published)
    }

    pub fn in_navigation() -> Condition {
        CmsPage::status.eq(PageStatus::Published) & CmsPage::show_in_nav.eq(true)
    }

    pub fn is_publicly_visible(&self) -> bool {
        self.status == PageStatus::Published
    }
}

impl From<&CmsPage> for Head {
    fn from(page: &CmsPage) -> Self {
        let title = page.seo_title.as_deref().unwrap_or(&page.title);
        let description = page
            .seo_description
            .clone()
            .or_else(|| page.summary.clone())
            .unwrap_or_else(|| page.body.squish().limit(160));

        let mut head = Head::new()
            .title(title)
            .description(description)
            .og_type(OgType::Website);

        if !page.is_publicly_visible() {
            head = head.hidden_from_robots();
        }

        head
    }
}

pub struct PagePolicy;

#[policy]
impl PagePolicy {
    pub fn view(user: Option<&User>, page: &CmsPage) -> Access {
        if page.is_publicly_visible() {
            return Access::allow();
        }

        if let Some(user) = user
            && (user.is_editor_or_admin() || user.id == page.user_id)
        {
            return Access::allow();
        }

        Access::deny_as_not_found()
    }

    pub fn create(user: &User) -> Access {
        if user.is_editor_or_admin() {
            Access::allow()
        } else {
            Access::deny("Only editors and administrators may manage site pages.")
        }
    }

    pub fn update(user: &User, _page: &CmsPage) -> Access {
        Self::create(user)
    }

    pub fn delete(user: &User, _page: &CmsPage) -> Access {
        Self::create(user)
    }
}

#[factory(CmsPage)]
pub struct CmsPageFactory;

impl CmsPageFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<CmsPage> {
        let title = fake.words(3).title();
        let slug = format!(
            "{}-{}",
            title.slug(),
            fake.unique().alphanumeric(4).to_lowercase()
        );

        create!(CmsPage {
            author: User::factory(),
            title,
            slug,
            summary: fake.sentence(),
            body: fake.paragraphs(3),
            template: "default",
            status: PageStatus::Draft,
            show_in_nav: false,
            nav_order: 0,
        })
    }

    pub fn published(self) -> Self {
        self.state(|page, _| {
            page.status(PageStatus::Published)
                .published_at(laravel::now().minus(1.hours()))
        })
    }

    pub fn in_nav(self, order: i32) -> Self {
        self.state(move |page, _| page.show_in_nav(true).nav_order(order))
    }
}
