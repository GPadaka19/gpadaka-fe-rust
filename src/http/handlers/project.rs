use laravel::head::schema::{Breadcrumbs, Person, Thing};
use laravel::head::{self, Head, OgImage};
use laravel::inertia::{self, Page, props};
use laravel::url;
use serde::Serialize;

use crate::models::{Profile, Project};

/// GET /projects/{project:slug}
pub async fn show(project: Project) -> laravel::Result<Page> {
    let profile = Profile::current().await?;
    let projects = Project::ordered().await?;
    let index = projects.iter().position(|other| other.id == project.id);
    let previous = index
        .and_then(|index| index.checked_sub(1))
        .and_then(|index| projects.get(index));
    let next = index.and_then(|index| projects.get(index + 1));

    head::merge(page_head(&project, &profile));

    Ok(inertia::render(
        "Project",
        props! {
            profile => ContactProps::from(&profile),
            project => ProjectProps::from(&project),
            previous => previous.map(ProjectLink::from),
            next => next.map(ProjectLink::from),
        },
    ))
}

fn page_head(project: &Project, profile: &Profile) -> Head {
    let home_url = url::to("/");
    let page_url = url::to(&format!("/projects/{}", project.slug));

    let mut work = Thing::new("CreativeWork")
        .set("name", &project.name)
        .set("description", &project.summary)
        .set("url", &page_url)
        .set("author", Person::new().name(&profile.name).url(&home_url));
    let mut head = Head::new().title(&project.name).description(&project.summary);

    if !project.tags.is_empty() {
        work = work.set("keywords", project.tags.join(", "));
    }

    if let Some(image) = &project.image {
        work = work.set("image", url::to(image));
        head = head.og_image(OgImage::new(image).alt(format!("Screenshot of {}", project.name)));
    }

    head.schema(work).schema(
        Breadcrumbs::new()
            .item(&profile.name, home_url)
            .item(&project.name, page_url),
    )
}

/// What the header and footer need...
#[derive(Serialize)]
pub(crate) struct ContactProps<'a> {
    name: &'a str,
    email: &'a str,
    github_url: &'a str,
    linkedin_url: &'a str,
    resume_url: Option<&'a str>,
    cv_available: bool,
}

impl<'a> From<&'a Profile> for ContactProps<'a> {
    fn from(profile: &'a Profile) -> Self {
        Self {
            name: &profile.name,
            email: &profile.email,
            github_url: &profile.github_url,
            linkedin_url: &profile.linkedin_url,
            resume_url: profile.resume_url.as_deref(),
            cv_available: profile.cv_path.is_some(),
        }
    }
}

#[derive(Serialize)]
struct ProjectProps<'a> {
    slug: &'a str,
    name: &'a str,
    summary: &'a str,
    tags: &'a [String],
    url: Option<&'a str>,
    repo_url: Option<&'a str>,
    image: Option<&'a str>,
    gallery: &'a [String],
    description_html: Option<String>,
}

impl<'a> From<&'a Project> for ProjectProps<'a> {
    fn from(project: &'a Project) -> Self {
        Self {
            slug: &project.slug,
            name: &project.name,
            summary: &project.summary,
            tags: &project.tags,
            url: project.url.as_deref(),
            repo_url: project.repo_url.as_deref(),
            image: project.image.as_deref(),
            gallery: &project.gallery,
            description_html: project.description_html(),
        }
    }
}

#[derive(Serialize)]
struct ProjectLink<'a> {
    slug: &'a str,
    name: &'a str,
}

impl<'a> From<&'a Project> for ProjectLink<'a> {
    fn from(project: &'a Project) -> Self {
        Self {
            slug: &project.slug,
            name: &project.name,
        }
    }
}
