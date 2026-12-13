use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct Profile {
    pub id: u64,
    pub name: String,
    pub role: String,
    pub tagline: String,
    pub location: String,
    pub email: String,
    pub github_url: String,
    pub linkedin_url: String,
    pub resume_url: Option<String>,
    pub about: String,
    /// The uploaded CV, on the private `local` disk: it's only sent through the request form.
    pub cv_path: Option<String>,
    pub cv_uploaded_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl Profile {
    /// The site has a single profile, created by the initial content migration...
    pub async fn current() -> laravel::Result<Self> {
        Self::query().order_by(Self::id).first_or_fail().await
    }

    pub fn paragraphs(&self) -> Vec<&str> {
        self.about
            .split("\n\n")
            .map(str::trim)
            .filter(|paragraph| !paragraph.is_empty())
            .collect()
    }
}
