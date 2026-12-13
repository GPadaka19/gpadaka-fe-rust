use laravel::model::model;
use laravel::time::Timestamp;
use laravel::time::civil::Date;

#[model]
pub struct Achievement {
    pub id: u64,
    pub title: String,
    pub achieved_on: Date,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl Achievement {
    pub async fn latest_first() -> laravel::Result<Vec<Self>> {
        Self::query()
            .order_by(Self::achieved_on.desc())
            .order_by(Self::id.desc())
            .get()
            .await
    }
}
