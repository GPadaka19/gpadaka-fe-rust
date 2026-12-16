use laravel::http::UploadedFile;
use laravel::storage;

pub mod achievements;
pub mod cv;
pub mod dashboard;
pub mod experiences;
pub mod focus_areas;
pub mod profile;
pub mod projects;
pub mod sessions;

/// Tags are typed as one comma-separated field in the admin forms...
fn split_tags(text: Option<&str>) -> Vec<String> {
    text.unwrap_or_default()
        .split(',')
        .map(str::trim)
        .filter(|tag| !tag.is_empty())
        .map(String::from)
        .collect()
}

/// Uploads go to the public disk, which Laravel serves at /storage...
async fn store_image(file: &UploadedFile, folder: &str) -> laravel::Result<String> {
    let path = file.store(folder).disk("public").await?;

    Ok(format!("/storage/{path}"))
}

async fn store_images(files: &[UploadedFile], folder: &str) -> laravel::Result<Vec<String>> {
    let mut paths = Vec::with_capacity(files.len());
    for file in files {
        paths.push(store_image(file, folder).await?);
    }

    Ok(paths)
}

/// Only uploaded images are deleted; the ones under public/images ship with the code...
async fn delete_image(image: Option<&str>) -> laravel::Result<()> {
    if let Some(path) = image.and_then(|image| image.strip_prefix("/storage/")) {
        storage::disk("public")?.delete(path).await?;
    }

    Ok(())
}
