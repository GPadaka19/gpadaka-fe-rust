use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::time::civil::Date;

use crate::models::Achievement;

#[laravel::input(fills = Achievement)]
#[validate(authenticated)]
pub struct AchievementForm {
    #[validate(required, max_length(255))]
    pub title: String,
    #[validate(required)]
    pub achieved_on: Date,
}

pub async fn index() -> laravel::Result<Page> {
    head::merge(Head::new().title("Achievements"));

    Ok(inertia::render(
        "admin/Achievements",
        props! { achievements => Achievement::latest_first().await? },
    ))
}

pub async fn create() -> Page {
    head::merge(Head::new().title("New achievement"));

    inertia::render("admin/AchievementForm", props! { achievement => None::<Achievement> })
}

pub async fn store(Valid(input): Valid<AchievementForm>) -> laravel::Result<Redirect> {
    create!(Achievement { ..input }).await?;

    inertia::flash("toast", "Achievement added.")?;
    Ok(redirect!(index))
}

pub async fn edit(achievement: Achievement) -> Page {
    head::merge(Head::new().title("Edit achievement"));

    inertia::render("admin/AchievementForm", props! { achievement => Some(achievement) })
}

pub async fn update(mut achievement: Achievement, Valid(input): Valid<AchievementForm>) -> laravel::Result<Redirect> {
    update!(achievement { ..input }).await?;

    inertia::flash("toast", "Achievement saved.")?;
    Ok(redirect!(index))
}

pub async fn destroy(achievement: Achievement) -> laravel::Result<Redirect> {
    achievement.delete().await?;

    inertia::flash("toast", "Achievement deleted.")?;
    Ok(redirect!(index))
}
