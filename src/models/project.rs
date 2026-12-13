use laravel::db::Json;
use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct Project {
    pub id: u64,
    pub slug: String,
    pub name: String,
    pub summary: String,
    pub description: Option<String>,
    #[default]
    pub tags: Json<Vec<String>>,
    pub url: Option<String>,
    pub repo_url: Option<String>,
    pub image: Option<String>,
    /// More screenshots for the project page, in the order they show.
    #[default]
    pub gallery: Json<Vec<String>>,
    #[default]
    pub position: i32,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl Project {
    /// The write-up as HTML. Raw HTML in the Markdown is escaped and unsafe link protocols such as
    /// `javascript:` are dropped, so the page can render it as is...
    pub fn description_html(&self) -> Option<String> {
        let description = self.description.as_deref()?.trim();
        if description.is_empty() {
            return None;
        }

        markdown::to_html_with_options(description, &markdown::Options::gfm()).ok()
    }

    pub async fn ordered() -> laravel::Result<Vec<Self>> {
        Self::query().order_by(Self::position).order_by(Self::id).get().await
    }
}
