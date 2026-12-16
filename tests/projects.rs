use laravel::model::{create, update};
use laravel::testing::prelude::*;

use app::models::{Project, User};

#[laravel::test]
async fn a_project_has_its_own_page(app: Application) {
    app.get("/projects/pothole-detection")
        .await
        .assert_inertia()
        .component("Project")
        .equals("project.name", "Pothole Detection System")
        .satisfies("project.description_html", |html: String| {
            html.starts_with("<p>Pothole Detection System finds potholes")
        })
        .equals("previous.slug", "laborlex-ai")
        .equals("next.slug", "certify-nft")
        .equals("profile.email", "hello@gpadaka.com");
}

#[laravel::test]
async fn a_project_shows_its_screenshots(app: Application) {
    app.get("/projects/laborlex-ai")
        .await
        .assert_inertia()
        .equals("project.image", "/images/projects/laborlex-ask.webp")
        .equals("project.gallery.0", "/images/projects/laborlex-screening.webp")
        .equals("project.gallery.1", "/images/projects/laborlex-welcome.webp");

    app.get("/projects/shift-master")
        .await
        .assert_inertia()
        .equals("project.image", "/images/projects/shiftmaster-jadwal.webp")
        .equals("project.gallery.0", "/images/projects/shiftmaster-roster.webp");
}

#[laravel::test]
async fn deep_fry_links_its_repository(app: Application) {
    app.get("/projects/deep-fry")
        .await
        .assert_inertia()
        .equals("project.name", "Deep Fry")
        .equals("project.repo_url", "https://github.com/GPadaka19/DeepFry")
        .equals("project.image", "/images/projects/deepfry.webp")
        .equals("project.gallery.1", "/images/projects/deepfry-client.webp")
        .equals("previous.slug", "shift-master")
        .equals("next.slug", "laborlex-ai");
}

#[laravel::test]
async fn offline_projects_link_only_their_source(app: Application) {
    for slug in ["pothole-detection", "certify-nft", "fintrack"] {
        app.get(format!("/projects/{slug}"))
            .await
            .assert_inertia()
            .equals("project.url", serde_json::Value::Null);
    }

    app.get("/projects/pothole-detection")
        .await
        .assert_inertia()
        .equals("project.repo_url", "https://github.com/GPadaka19/D20-FE");
}

#[laravel::test]
async fn the_first_and_last_projects_link_one_way(app: Application) {
    app.get("/projects/shift-master")
        .await
        .assert_inertia()
        .equals("previous", serde_json::Value::Null)
        .equals("next.slug", "deep-fry");

    app.get("/projects/fintrack")
        .await
        .assert_inertia()
        .equals("previous.slug", "certify-nft")
        .equals("next", serde_json::Value::Null);
}

#[laravel::test]
async fn a_project_page_is_ready_for_search_engines(app: Application) {
    app.get("/projects/fintrack")
        .await
        .assert_head()
        .title("Fintrack · Gusti Padaka")
        .meta("og:image:alt", "Screenshot of Fintrack")
        .has("og:image")
        .has("description")
        .has("canonical")
        .schema("CreativeWork")
        .schema("BreadcrumbList")
        .missing("robots");
}

#[laravel::test]
async fn unknown_projects_are_not_found(app: Application) {
    app.get("/projects/missing")
        .await
        .assert_not_found()
        .assert_head()
        .has("robots");
}

#[laravel::test]
async fn the_home_page_links_cards_without_the_write_ups(app: Application) {
    app.get("/")
        .await
        .assert_inertia()
        .equals("projects.0.slug", "shift-master")
        .missing("projects.0.description");
}

#[laravel::test]
async fn html_in_a_write_up_is_escaped(app: Application) -> laravel::Result<()> {
    let mut project = Project::query()
        .filter(Project::slug.eq("fintrack"))
        .first_or_fail()
        .await?;
    update!(project {
        description: Some(
            "## Notes\n\n<script>alert(1)</script>\n\n[click](javascript:alert(1)) and [docs](https://example.com)"
                .to_string()
        ),
    })
    .await?;

    app.get("/projects/fintrack")
        .await
        .assert_inertia()
        .satisfies("project.description_html", |html: String| {
            html.contains("<h2>Notes</h2>")
                && !html.contains("<script>")
                && html.contains("&lt;script&gt;")
                && !html.contains("javascript:")
                && html.contains(r#"<a href="https://example.com">docs</a>"#)
        });

    Ok(())
}

#[laravel::test]
async fn the_write_up_is_edited_in_the_admin_area(app: Application) -> laravel::Result<()> {
    let user = create!(User {
        name: "Gusti Padaka",
        email: "admin@example.com",
        password: "correct horse battery",
    })
    .await?;
    let project = Project::query()
        .filter(Project::slug.eq("certify-nft"))
        .first_or_fail()
        .await?;

    app.post(format!("/admin/projects/{}", project.id))
        .acting_as(&user)
        .form([
            ("_method", "put"),
            ("slug", "certify-nft"),
            ("name", "Certify-NFT"),
            ("summary", "NFT certificates."),
            ("description", "A **new** write-up."),
            ("position", "3"),
        ])
        .await
        .assert_redirect_to("/admin/projects");

    app.get("/projects/certify-nft")
        .await
        .assert_inertia()
        .equals("project.description_html", "<p>A <strong>new</strong> write-up.</p>");

    Ok(())
}

#[laravel::test]
async fn the_sitemap_lists_every_page(app: Application) {
    app.get("/sitemap.xml")
        .await
        .assert_ok()
        .assert_header_contains("content-type", "application/xml")
        .assert_see("<urlset")
        .assert_see("/projects/shift-master</loc>")
        .assert_see("/projects/fintrack</loc>")
        .assert_see("<lastmod>");
}

#[laravel::test]
async fn robots_txt_points_at_the_sitemap(app: Application) {
    app.get("/robots.txt")
        .await
        .assert_ok()
        .assert_header_contains("content-type", "text/plain")
        .assert_see("User-agent: *")
        .assert_see("/sitemap.xml");
}

#[laravel::test]
async fn a_project_without_tags_or_a_screenshot_still_has_a_page(app: Application) -> laravel::Result<()> {
    let mut project = Project::query()
        .filter(Project::slug.eq("shift-master"))
        .first_or_fail()
        .await?;
    update!(project {
        tags: laravel::db::Json(Vec::new()),
        image: None,
        description: None,
    })
    .await?;

    app.get("/projects/shift-master")
        .await
        .assert_ok()
        .assert_inertia()
        .equals("project.image", serde_json::Value::Null)
        .equals("project.description_html", serde_json::Value::Null);

    app.get("/projects/shift-master")
        .await
        .assert_head()
        .meta("og:image:alt", "Gusti Padaka, business development & web developer")
        .schema("CreativeWork");

    Ok(())
}
