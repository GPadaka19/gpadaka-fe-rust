use laravel::head::schema::Person;
use laravel::head::{self, Head};
use laravel::inertia::{self, Page};

use crate::content;

pub async fn show() -> Page {
    let portfolio = content::portfolio();
    let profile = &portfolio.profile;

    head::merge(
        Head::new()
            .exact_title(format!("{} · {}", profile.name, profile.role))
            .description(profile.tagline)
            .schema(
                Person::new()
                    .name(profile.name)
                    .url(laravel::config().app.url.clone())
                    .same_as([profile.github, profile.linkedin])
                    .set("jobTitle", profile.role)
                    .set("email", format!("mailto:{}", profile.email)),
            ),
    );

    inertia::render("Home", portfolio)
}
