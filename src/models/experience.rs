use laravel::db::Json;
use laravel::model::model;
use laravel::time::Timestamp;
use laravel::time::civil::Date;

#[model]
pub struct Experience {
    pub id: u64,
    pub role: String,
    pub organization: String,
    pub summary: String,
    #[default]
    pub tags: Json<Vec<String>>,
    pub started_on: Date,
    pub ended_on: Option<Date>,
    /// Certificate images, in the order they show.
    #[default]
    pub certificates: Json<Vec<String>>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl Experience {
    pub async fn latest_first() -> laravel::Result<Vec<Self>> {
        Self::query()
            .order_by(Self::started_on.desc())
            .order_by(Self::id.desc())
            .get()
            .await
    }

    /// Like "Oct 2025 — Now"...
    pub fn period(&self) -> String {
        let end = self
            .ended_on
            .map_or_else(|| "Now".to_string(), |ended_on| ended_on.strftime("%b %Y").to_string());

        format!("{} — {end}", self.started_on.strftime("%b %Y"))
    }
}
