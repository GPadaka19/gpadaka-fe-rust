use laravel::db::Json;
use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::time::civil::Date;

use super::split_tags;
use crate::models::Experience;

#[laravel::input(fills = Experience)]
#[validate(authenticated)]
pub struct ExperienceForm {
    #[validate(required, max_length(255))]
    pub role: String,
    #[validate(required, max_length(255))]
    pub organization: String,
    #[validate(required, max_length(2000))]
    pub summary: String,
    #[fill(skip)]
    #[validate(max_length(500))]
    pub tags: Option<String>,
    #[validate(required)]
    pub started_on: Date,
    #[validate(after_or_equal(started_on))]
    pub ended_on: Option<Date>,
}

pub async fn index() -> laravel::Result<Page> {
    head::merge(Head::new().title("Experience"));

    Ok(inertia::render(
        "admin/Experiences",
        props! { experiences => Experience::latest_first().await? },
    ))
}

pub async fn create() -> Page {
    head::merge(Head::new().title("New experience"));

    inertia::render("admin/ExperienceForm", props! { experience => None::<Experience> })
}

pub async fn store(Valid(input): Valid<ExperienceForm>) -> laravel::Result<Redirect> {
    create!(Experience {
        tags: Json(split_tags(input.tags.as_deref())),
        ..&input
    })
    .await?;

    inertia::flash("toast", "Experience added.")?;
    Ok(redirect!(index))
}

pub async fn edit(experience: Experience) -> Page {
    head::merge(Head::new().title("Edit experience"));

    inertia::render("admin/ExperienceForm", props! { experience => Some(experience) })
}

pub async fn update(mut experience: Experience, Valid(input): Valid<ExperienceForm>) -> laravel::Result<Redirect> {
    update!(experience {
        tags: Json(split_tags(input.tags.as_deref())),
        ..&input
    })
    .await?;

    inertia::flash("toast", "Experience saved.")?;
    Ok(redirect!(index))
}

pub async fn destroy(experience: Experience) -> laravel::Result<Redirect> {
    experience.delete().await?;

    inertia::flash("toast", "Experience deleted.")?;
    Ok(redirect!(index))
}
