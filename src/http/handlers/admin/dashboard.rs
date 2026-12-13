use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};

use crate::models::{Achievement, Experience, FocusArea, Profile, Project};

#[laravel::auth::page(home)]
pub async fn show() -> laravel::Result<Page> {
    head::merge(Head::new().title("Dashboard"));

    Ok(inertia::render(
        "admin/Dashboard",
        props! {
            profile => Profile::current().await?,
            counts => props! {
                experiences => Experience::query().count().await?,
                projects => Project::query().count().await?,
                achievements => Achievement::query().count().await?,
                focus_areas => FocusArea::query().count().await?,
            },
        },
    ))
}
