use laravel::db::Json;
use laravel::head::{self, Head};
use laravel::http::UploadedFile;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::storage;
use laravel::validation::{DatabaseRules, Rule, Rules, ValidatesRequest};

use super::split_tags;
use crate::models::Project;

#[laravel::input(fills = Project)]
pub struct ProjectForm {
    #[transform(lowercase)]
    #[validate(required, max_length(100), ascii, alpha_dash)]
    pub slug: String,
    #[validate(required, max_length(255))]
    pub name: String,
    #[validate(required, max_length(1000))]
    pub summary: String,
    #[validate(max_length(20000))]
    pub description: Option<String>,
    #[fill(skip)]
    #[validate(max_length(500))]
    pub tags: Option<String>,
    #[validate(url, max_length(255))]
    pub url: Option<String>,
    #[validate(url, max_length(255))]
    pub repo_url: Option<String>,
    #[validate(required, min_value(0), max_value(1000))]
    pub position: i32,
    #[fill(skip)]
    #[validate(image, max_kilobytes(4096))]
    pub image_file: Option<UploadedFile>,
    #[fill(skip)]
    #[serde(default)]
    pub remove_image: bool,
    #[fill(skip)]
    #[serde(default)]
    #[validate(max_items(10), image, max_kilobytes(4096))]
    pub gallery_files: Vec<UploadedFile>,
    #[fill(skip)]
    #[serde(default)]
    pub remove_gallery: Vec<String>,
}

impl ValidatesRequest for ProjectForm {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        request.authenticated().await
    }

    /// The same form adds and edits projects; an edit may keep the project's own slug...
    async fn rules(&self, request: &Request, rules: Rules) -> laravel::Result<Rules> {
        let unique = match request.route("project") {
            Some(_) => Rule::unique(Project::slug).ignore_route::<Project>("project"),
            None => Rule::unique(Project::slug),
        };

        Ok(rules.field("slug", [unique]))
    }
}

pub async fn index() -> laravel::Result<Page> {
    head::merge(Head::new().title("Projects"));

    Ok(inertia::render(
        "admin/Projects",
        props! { projects => Project::ordered().await? },
    ))
}

pub async fn create() -> Page {
    head::merge(Head::new().title("New project"));

    inertia::render("admin/ProjectForm", props! { project => None::<Project> })
}

pub async fn store(Valid(input): Valid<ProjectForm>) -> laravel::Result<Redirect> {
    let image = match &input.image_file {
        Some(file) => Some(store_image(file).await?),
        None => None,
    };

    create!(Project {
        tags: Json(split_tags(input.tags.as_deref())),
        image,
        gallery: Json(store_images(&input.gallery_files).await?),
        ..&input
    })
    .await?;

    inertia::flash("toast", "Project added.")?;
    Ok(redirect!(index))
}

pub async fn edit(project: Project) -> Page {
    head::merge(Head::new().title("Edit project"));

    inertia::render("admin/ProjectForm", props! { project => Some(project) })
}

pub async fn update(mut project: Project, Valid(input): Valid<ProjectForm>) -> laravel::Result<Redirect> {
    let previous = project.image.clone();
    let image = match &input.image_file {
        Some(file) => Some(store_image(file).await?),
        None if input.remove_image => None,
        None => previous.clone(),
    };

    let (removed, mut gallery): (Vec<_>, Vec<_>) = project
        .gallery
        .iter()
        .cloned()
        .partition(|screenshot| input.remove_gallery.contains(screenshot));
    gallery.extend(store_images(&input.gallery_files).await?);

    update!(project {
        tags: Json(split_tags(input.tags.as_deref())),
        image: image.clone(),
        gallery: Json(gallery),
        ..&input
    })
    .await?;

    if previous != image {
        delete_image(previous.as_deref()).await?;
    }
    for screenshot in &removed {
        delete_image(Some(screenshot)).await?;
    }

    inertia::flash("toast", "Project saved.")?;
    Ok(redirect!(index))
}

pub async fn destroy(project: Project) -> laravel::Result<Redirect> {
    let image = project.image.clone();
    let gallery = project.gallery.clone();

    project.delete().await?;
    delete_image(image.as_deref()).await?;
    for screenshot in gallery.iter() {
        delete_image(Some(screenshot)).await?;
    }

    inertia::flash("toast", "Project deleted.")?;
    Ok(redirect!(index))
}

/// Uploads go to the public disk, which Laravel serves at /storage...
async fn store_image(file: &UploadedFile) -> laravel::Result<String> {
    let path = file.store("projects").disk("public").await?;

    Ok(format!("/storage/{path}"))
}

async fn store_images(files: &[UploadedFile]) -> laravel::Result<Vec<String>> {
    let mut paths = Vec::with_capacity(files.len());
    for file in files {
        paths.push(store_image(file).await?);
    }

    Ok(paths)
}

/// Only uploaded images are deleted; the launch screenshots under public/images ship with the code...
async fn delete_image(image: Option<&str>) -> laravel::Result<()> {
    if let Some(path) = image.and_then(|image| image.strip_prefix("/storage/")) {
        storage::disk("public")?.delete(path).await?;
    }

    Ok(())
}
