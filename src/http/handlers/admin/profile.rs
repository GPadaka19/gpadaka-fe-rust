use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;

use crate::models::Profile;

#[laravel::input(fills = Profile)]
#[validate(authenticated)]
pub struct ProfileForm {
    #[validate(required, max_length(255))]
    pub name: String,
    #[validate(required, max_length(255))]
    pub role: String,
    #[validate(required, max_length(255))]
    pub tagline: String,
    #[validate(required, max_length(255))]
    pub location: String,
    #[transform(lowercase)]
    #[validate(required, email, max_length(255))]
    pub email: String,
    #[validate(required, url, max_length(255))]
    pub github_url: String,
    #[validate(required, url, max_length(255))]
    pub linkedin_url: String,
    #[validate(url, max_length(255))]
    pub resume_url: Option<String>,
    #[validate(required, max_length(5000))]
    pub about: String,
}

pub async fn edit() -> laravel::Result<Page> {
    head::merge(Head::new().title("Profile"));

    Ok(inertia::render(
        "admin/Profile",
        props! { profile => Profile::current().await? },
    ))
}

pub async fn update(Valid(input): Valid<ProfileForm>) -> laravel::Result<Redirect> {
    let mut profile = Profile::current().await?;

    update!(profile { ..input }).await?;

    inertia::flash("toast", "Profile saved.")?;
    Ok(redirect!(edit))
}
