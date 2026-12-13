use laravel::db::Json;
use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct Project {
    pub id: u64,
    pub slug: String,
    pub name: String,
    pub summary: String,
    #[default]
    pub tags: Json<Vec<String>>,
    pub url: Option<String>,
    pub repo_url: Option<String>,
    pub image: Option<String>,
    #[default]
    pub position: i32,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl Project {
    pub async fn ordered() -> laravel::Result<Vec<Self>> {
        Self::query().order_by(Self::position).order_by(Self::id).get().await
    }
}
