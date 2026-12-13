use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;

use crate::models::FocusArea;

#[laravel::input(fills = FocusArea)]
#[validate(authenticated)]
pub struct FocusAreaForm {
    #[validate(required, max_length(255))]
    pub title: String,
    #[validate(required, max_length(500))]
    pub description: String,
    #[validate(required, min_value(0), max_value(1000))]
    pub position: i32,
}

pub async fn index() -> laravel::Result<Page> {
    head::merge(Head::new().title("Focus areas"));

    Ok(inertia::render(
        "admin/FocusAreas",
        props! { focus_areas => FocusArea::ordered().await? },
    ))
}

pub async fn create() -> Page {
    head::merge(Head::new().title("New focus area"));

    inertia::render("admin/FocusAreaForm", props! { focus_area => None::<FocusArea> })
}

pub async fn store(Valid(input): Valid<FocusAreaForm>) -> laravel::Result<Redirect> {
    create!(FocusArea { ..input }).await?;

    inertia::flash("toast", "Focus area added.")?;
    Ok(redirect!(index))
}

pub async fn edit(focus_area: FocusArea) -> Page {
    head::merge(Head::new().title("Edit focus area"));

    inertia::render("admin/FocusAreaForm", props! { focus_area => Some(focus_area) })
}

pub async fn update(mut focus_area: FocusArea, Valid(input): Valid<FocusAreaForm>) -> laravel::Result<Redirect> {
    update!(focus_area { ..input }).await?;

    inertia::flash("toast", "Focus area saved.")?;
    Ok(redirect!(index))
}

pub async fn destroy(focus_area: FocusArea) -> laravel::Result<Redirect> {
    focus_area.delete().await?;

    inertia::flash("toast", "Focus area deleted.")?;
    Ok(redirect!(index))
}
