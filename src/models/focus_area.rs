use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct FocusArea {
    pub id: u64,
    pub title: String,
    pub description: String,
    #[default]
    pub position: i32,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl FocusArea {
    pub async fn ordered() -> laravel::Result<Vec<Self>> {
        Self::query().order_by(Self::position).order_by(Self::id).get().await
    }
}
