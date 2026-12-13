use laravel::prelude::*;
use laravel::url;

use crate::models::{Profile, Project};

/// GET /robots.txt
pub async fn robots() -> impl IntoResponse {
    format!("User-agent: *\nAllow: /\n\nSitemap: {}\n", url::to("/sitemap.xml"))
        .with_header("content-type", "text/plain; charset=utf-8")
}

/// GET /sitemap.xml, listing the home page and every project page.
pub async fn sitemap() -> laravel::Result<impl IntoResponse> {
    let profile = Profile::current().await?;
    let projects = Project::ordered().await?;

    let home_modified = projects
        .iter()
        .map(|project| &project.updated_at)
        .chain([&profile.updated_at])
        .max()
        .expect("the profile is always there");

    let mut xml = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n",
    );
    push_url(&mut xml, &url::to("/"), &home_modified.strftime("%Y-%m-%d").to_string());
    for project in &projects {
        push_url(
            &mut xml,
            &url::to(&format!("/projects/{}", project.slug)),
            &project.updated_at.strftime("%Y-%m-%d").to_string(),
        );
    }
    xml.push_str("</urlset>\n");

    Ok(xml.with_header("content-type", "application/xml; charset=utf-8"))
}

fn push_url(xml: &mut String, location: &str, modified: &str) {
    let location = location.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;");

    xml.push_str(&format!(
        "  <url><loc>{location}</loc><lastmod>{modified}</lastmod></url>\n"
    ));
}
