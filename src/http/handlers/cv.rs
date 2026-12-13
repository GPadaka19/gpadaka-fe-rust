use laravel::config::Section;
use laravel::head::{self, Head, Robots};
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::storage::{self, FileResponse};
use laravel::url;
use laravel::validation::{ValidRequest, invalid};
use serde::Serialize;
use serde_json::json;

use crate::config::services::{Telegram, Turnstile};
use crate::integrations::{telegram, turnstile};
use crate::models::cv_request::PURPOSES;
use crate::models::{CvRequest, Profile};

#[laravel::input(fills = CvRequest)]
#[validate(anyone)]
pub struct CvRequestForm {
    #[validate(required, max_length(100))]
    pub name: String,
    #[transform(lowercase)]
    #[validate(required, email, max_length(255))]
    pub email: String,
    #[validate(required, max_length(150))]
    pub organization: String,
    #[validate(required, one_of("hiring", "freelance", "collaboration", "event", "other"))]
    pub purpose: String,
    #[validate(required, max_length(1000))]
    pub message: String,
    /// The token the Turnstile widget gives the visitor.
    #[fill(skip)]
    pub turnstile: Option<String>,
}

/// GET /cv
pub async fn create(turnstile: Section<Turnstile>) -> laravel::Result<Page> {
    let profile = Profile::current().await?;

    head::merge(
        Head::new()
            .title("Download my CV")
            .description(format!("Download {}'s CV.", profile.name))
            .robots([Robots::NoIndex, Robots::Follow]),
    );

    Ok(inertia::render(
        "Cv",
        props! {
            profile => super::project::ContactProps::from(&profile),
            available => profile.cv_path.is_some() && turnstile.is_configured(),
            site_key => turnstile.site_key.clone(),
            purposes => PURPOSES.iter().map(|(value, label)| Purpose { value, label }).collect::<Vec<_>>(),
        },
    ))
}

/// POST /cv: checks the visitor, records who asked, and hands back a download link that works for a
/// few minutes.
pub async fn store(
    turnstile_config: Section<Turnstile>,
    telegram_config: Section<Telegram>,
    form: ValidRequest<CvRequestForm>,
) -> laravel::Result<Redirect> {
    let ip = form.request().ip().to_string();

    if rate_limit::attempt(&format!("cv:{ip}"), Limit::per_hour(10))
        .await?
        .is_err()
    {
        invalid!(form => "That's a lot of requests from your network. Try again in an hour.");
    }

    let profile = Profile::current().await?;
    if profile.cv_path.is_none() {
        invalid!(form => "The CV isn't available right now. Email me and I'll send it over.");
    }

    let token = form.turnstile.as_deref().unwrap_or_default();
    if !turnstile::verify(&turnstile_config, token, &ip).await {
        invalid!(turnstile => "Please confirm you're not a robot, then try again.");
    }

    let cv_request = create!(CvRequest { ..&*form }).await?;
    telegram::notify_cv_request(&telegram_config, &cv_request)?;

    let download_url = url::temporary_signed_route(download, 15.minutes(), &cv_request)?;
    inertia::flash("cv", json!({ "name": cv_request.name, "url": download_url }))?;

    Ok(redirect!(create))
}

/// GET /cv/download/{cv_request}, a signed link from `store`.
pub async fn download(mut cv_request: CvRequest) -> laravel::Result<FileResponse> {
    let profile = Profile::current().await?;
    laravel::abort_unless(profile.cv_path.is_some(), 404)?;

    if cv_request.downloaded_at.is_none() {
        update!(cv_request {
            downloaded_at: Some(laravel::now())
        })
        .await?;
    }

    let file_name = format!("{} CV.pdf", profile.name);
    Ok(storage::disk("local")?
        .download(profile.cv_path.as_deref().unwrap_or_default())?
        .name(&file_name))
}

#[derive(Serialize)]
struct Purpose {
    value: &'static str,
    label: &'static str,
}
