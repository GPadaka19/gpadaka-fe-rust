use laravel::head::{self, Head};
use laravel::http::UploadedFile;
use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;
use laravel::storage::{self, FileResponse};
use laravel::time::Timestamp;
use serde::Serialize;

use crate::models::{CvRequest, Profile};

#[laravel::input]
#[validate(authenticated)]
pub struct CvUpload {
    #[validate(required, mimes("pdf"), max_kilobytes(5120))]
    pub cv_file: UploadedFile,
}

/// GET /admin/cv: the uploaded file and everyone who asked for it.
pub async fn show() -> laravel::Result<Page> {
    head::merge(Head::new().title("CV"));

    let profile = Profile::current().await?;
    let requests = CvRequest::query().order_by(CvRequest::id.desc()).get().await?;

    Ok(inertia::render(
        "admin/Cv",
        props! {
            uploaded_at => profile.cv_path.as_ref().and(profile.cv_uploaded_at.as_ref()),
            requests => requests.iter().map(RequestRow::from).collect::<Vec<_>>(),
        },
    ))
}

/// POST /admin/cv: uploads a CV, replacing the one before.
pub async fn store(Valid(form): Valid<CvUpload>) -> laravel::Result<Redirect> {
    let path = form.cv_file.store("cv").disk("local").await?;
    let mut profile = Profile::current().await?;
    let previous = profile.cv_path.clone();

    update!(profile {
        cv_path: Some(path),
        cv_uploaded_at: Some(laravel::now()),
    })
    .await?;

    if let Some(previous) = previous {
        storage::disk("local")?.delete(&previous).await?;
    }

    inertia::flash("toast", "CV uploaded.")?;
    Ok(redirect!(show))
}

/// DELETE /admin/cv: takes the CV down; the form says it isn't available until a new one is uploaded.
pub async fn destroy() -> laravel::Result<Redirect> {
    let mut profile = Profile::current().await?;
    let previous = profile.cv_path.clone();

    update!(profile {
        cv_path: None,
        cv_uploaded_at: None,
    })
    .await?;

    if let Some(previous) = previous {
        storage::disk("local")?.delete(&previous).await?;
    }

    inertia::flash("toast", "CV removed.")?;
    Ok(redirect!(show))
}

/// GET /admin/cv/file: opens the uploaded CV in the browser.
pub async fn file() -> laravel::Result<FileResponse> {
    let profile = Profile::current().await?;
    laravel::abort_unless(profile.cv_path.is_some(), 404)?;

    storage::disk("local")?.response(profile.cv_path.as_deref().unwrap_or_default())
}

/// DELETE /admin/cv/requests/{cv_request}
pub async fn destroy_request(cv_request: CvRequest) -> laravel::Result<Redirect> {
    cv_request.delete().await?;

    inertia::flash("toast", "Request deleted.")?;
    Ok(redirect!(show))
}

#[derive(Serialize)]
struct RequestRow<'a> {
    id: u64,
    name: &'a str,
    email: &'a str,
    organization: Option<&'a str>,
    purpose: &'a str,
    message: Option<&'a str>,
    downloaded_at: Option<&'a Timestamp>,
    created_at: &'a Timestamp,
}

impl<'a> From<&'a CvRequest> for RequestRow<'a> {
    fn from(cv_request: &'a CvRequest) -> Self {
        Self {
            id: cv_request.id,
            name: &cv_request.name,
            email: &cv_request.email,
            organization: cv_request.organization.as_deref(),
            purpose: cv_request.purpose_label(),
            message: cv_request.message.as_deref(),
            downloaded_at: cv_request.downloaded_at.as_ref(),
            created_at: &cv_request.created_at,
        }
    }
}
