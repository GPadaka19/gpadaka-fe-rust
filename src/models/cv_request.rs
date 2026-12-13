use laravel::model::model;
use laravel::time::Timestamp;

/// Why someone wants the CV, as the form offers it: the value stored, and the label shown.
pub const PURPOSES: [(&str, &str); 5] = [
    ("hiring", "Hiring for a full-time role or internship"),
    ("freelance", "A freelance or contract project"),
    ("collaboration", "Collaboration or research"),
    ("event", "An event or speaking invitation"),
    ("other", "Something else"),
];

#[model]
pub struct CvRequest {
    pub id: u64,
    pub name: String,
    pub email: String,
    pub organization: Option<String>,
    pub purpose: String,
    pub message: Option<String>,
    pub downloaded_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl CvRequest {
    pub fn purpose_label(&self) -> &str {
        PURPOSES
            .iter()
            .find(|(value, _)| *value == self.purpose)
            .map_or(self.purpose.as_str(), |(_, label)| label)
    }
}
