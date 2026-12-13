pub mod achievements;
pub mod cv;
pub mod dashboard;
pub mod experiences;
pub mod focus_areas;
pub mod profile;
pub mod projects;
pub mod sessions;

/// Tags are typed as one comma-separated field in the admin forms...
fn split_tags(text: Option<&str>) -> Vec<String> {
    text.unwrap_or_default()
        .split(',')
        .map(str::trim)
        .filter(|tag| !tag.is_empty())
        .map(String::from)
        .collect()
}
