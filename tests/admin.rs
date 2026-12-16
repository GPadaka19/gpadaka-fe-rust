use laravel::http::client::Attachment;
use laravel::model::create;
use laravel::storage;
use laravel::testing::prelude::*;
use serde_json::json;

use app::models::{Achievement, Experience, Profile, Project, User};

async fn admin() -> laravel::Result<User> {
    create!(User {
        name: "Gusti Padaka",
        email: "admin@example.com",
        password: "correct horse battery",
    })
    .await
}

#[laravel::test]
async fn guests_are_sent_to_the_login_page(app: Application) {
    app.get("/admin").await.assert_redirect_to("/admin/login");
    app.get("/admin/projects").await.assert_redirect_to("/admin/login");
    app.post("/admin/projects").await.assert_redirect_to("/admin/login");
}

fn app_with_admin_domain() -> Application {
    app::testing::configure()
        .with_env("ADMIN_DOMAIN", "admin.localhost")
        .create()
}

#[laravel::test(app = app_with_admin_domain)]
async fn the_admin_area_answers_only_on_its_domain(app: Application) {
    app.get("/admin/login").await.assert_not_found();
    app.get("/admin").await.assert_not_found();
    app.get("/").await.assert_ok();

    app.get("/admin/login")
        .header("host", "admin.localhost")
        .await
        .assert_ok();
    app.get("/")
        .header("host", "admin.localhost")
        .await
        .assert_redirect_to("/admin");
}

#[laravel::test(app = app_with_admin_domain)]
async fn the_admin_logs_in_on_the_admin_domain(app: Application) -> laravel::Result<()> {
    let user = admin().await?;

    app.get("/admin")
        .header("host", "admin.localhost")
        .await
        .assert_redirect_to("/admin/login");
    app.post("/admin/login")
        .header("host", "admin.localhost")
        .form([("email", "admin@example.com"), ("password", "correct horse battery")])
        .await
        .assert_redirect_to("/admin")
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn the_login_page_is_hidden_from_search_engines(app: Application) {
    app.get("/admin/login")
        .await
        .assert_ok()
        .assert_head()
        .title("Log in · Admin")
        .has("robots");
}

#[laravel::test]
async fn the_admin_logs_in_with_the_right_password(app: Application) -> laravel::Result<()> {
    let user = admin().await?;

    app.post("/admin/login")
        .form([("email", "Admin@Example.com"), ("password", "correct horse battery")])
        .await
        .assert_redirect_to("/admin")
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn a_wrong_password_is_refused(app: Application) -> laravel::Result<()> {
    admin().await?;

    app.post("/admin/login")
        .from("/admin/login")
        .form([("email", "admin@example.com"), ("password", "wrong")])
        .await
        .assert_redirect_back_with_errors(&["email"])
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn login_attempts_are_throttled(app: Application) -> laravel::Result<()> {
    admin().await?;

    for _ in 0..5 {
        app.post("/admin/login")
            .from("/admin/login")
            .form([("email", "admin@example.com"), ("password", "wrong")])
            .await;
    }

    app.post("/admin/login")
        .from("/admin/login")
        .form([("email", "admin@example.com"), ("password", "correct horse battery")])
        .await
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn the_admin_logs_out(app: Application) -> laravel::Result<()> {
    let user = admin().await?;

    app.post("/admin/logout")
        .acting_as(&user)
        .await
        .assert_redirect_to("/")
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn the_dashboard_counts_the_content(app: Application) -> laravel::Result<()> {
    let user = admin().await?;

    app.get("/admin")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("admin/Dashboard")
        .equals("counts.projects", 6)
        .equals("counts.experiences", 7)
        .equals("user.email", "admin@example.com");

    Ok(())
}

#[laravel::test]
async fn the_profile_is_updated(app: Application) -> laravel::Result<()> {
    let user = admin().await?;

    app.put("/admin/profile")
        .acting_as(&user)
        .form([
            ("name", "Gusti Padaka"),
            ("role", "Software engineer"),
            ("tagline", "A new tagline."),
            ("location", "South Jakarta, Indonesia"),
            ("email", "gustipadaka19@gmail.com"),
            ("github_url", "https://github.com/GPadaka19"),
            ("linkedin_url", "https://www.linkedin.com/in/gustipadaka"),
            ("resume_url", ""),
            ("about", "First paragraph.\n\nSecond paragraph."),
        ])
        .await
        .assert_redirect_to("/admin/profile/edit");

    let profile = Profile::current().await?;
    assert_eq!(profile.role, "Software engineer");
    assert_eq!(profile.resume_url, None);

    app.get("/")
        .await
        .assert_inertia()
        .equals("profile.role", "Software engineer")
        .equals("profile.about", json!(["First paragraph.", "Second paragraph."]));

    Ok(())
}

#[laravel::test]
async fn an_experience_is_added_edited_and_deleted(app: Application) -> laravel::Result<()> {
    let user = admin().await?;

    app.post("/admin/experiences")
        .acting_as(&user)
        .form([
            ("role", "Backend Engineer"),
            ("organization", "Acme"),
            ("summary", "Builds APIs."),
            ("tags", "Rust, PostgreSQL , ,"),
            ("started_on", "2026-11-01"),
            ("ended_on", ""),
        ])
        .await
        .assert_redirect_to("/admin/experiences");

    let experience = Experience::query()
        .filter(Experience::organization.eq("Acme"))
        .first_or_fail()
        .await?;
    assert_eq!(*experience.tags, ["Rust", "PostgreSQL"]);
    assert_eq!(experience.ended_on, None);

    app.get("/")
        .await
        .assert_inertia()
        .equals("experiences.0.role", "Backend Engineer")
        .equals("experiences.0.period", "Nov 2026 — Now");

    app.put(format!("/admin/experiences/{}", experience.id))
        .acting_as(&user)
        .form([
            ("role", "Backend Engineer"),
            ("organization", "Acme"),
            ("summary", "Builds APIs."),
            ("tags", "Rust"),
            ("started_on", "2026-11-01"),
            ("ended_on", "2026-12-01"),
        ])
        .await
        .assert_redirect_to("/admin/experiences");

    let experience = Experience::find(experience.id)
        .await?
        .expect("the experience still exists");
    assert_eq!(experience.period(), "Nov 2026 — Dec 2026");

    app.delete(format!("/admin/experiences/{}", experience.id))
        .acting_as(&user)
        .await
        .assert_redirect_to("/admin/experiences");

    assert!(Experience::find(experience.id).await?.is_none());

    Ok(())
}

#[laravel::test]
async fn an_experience_gets_certificates_and_loses_one(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("public")?;
    let user = admin().await?;
    let experience = Experience::query()
        .filter(Experience::role.eq("Master Trainer"))
        .first_or_fail()
        .await?;
    let form = [
        ("_method", "put"),
        ("role", "Master Trainer"),
        ("organization", "Yayasan Sagasitas Indonesia"),
        ("summary", "Taught cloud computing."),
        ("tags", "AWS"),
        ("started_on", "2021-05-01"),
        ("ended_on", "2025-02-01"),
    ];

    app.post(format!("/admin/experiences/{}", experience.id))
        .acting_as(&user)
        .attach("certificate_files[]", Attachment::fake_image("talenta.png", 1280, 900))
        .attach("certificate_files[]", Attachment::fake_image("trainer.png", 1280, 900))
        .form(form)
        .await
        .assert_redirect_to("/admin/experiences");

    let experience = Experience::find(experience.id)
        .await?
        .expect("the experience still exists");
    assert_eq!(experience.certificates.len(), 2);
    let (first, second) = (experience.certificates[0].clone(), experience.certificates[1].clone());
    disk.assert_exists(first.trim_start_matches("/storage/")).await;

    app.post(format!("/admin/experiences/{}", experience.id))
        .acting_as(&user)
        .form([form.as_slice(), &[("remove_certificates[]", first.as_str())]].concat())
        .await
        .assert_redirect_to("/admin/experiences");

    let experience = Experience::find(experience.id)
        .await?
        .expect("the experience still exists");
    assert_eq!(experience.certificates.as_slice(), std::slice::from_ref(&second));
    disk.assert_missing(first.trim_start_matches("/storage/")).await;

    app.delete(format!("/admin/experiences/{}", experience.id))
        .acting_as(&user)
        .await
        .assert_redirect_to("/admin/experiences");
    disk.assert_missing(second.trim_start_matches("/storage/")).await;

    Ok(())
}

#[laravel::test]
async fn an_experience_cannot_end_before_it_starts(app: Application) -> laravel::Result<()> {
    let user = admin().await?;

    app.post("/admin/experiences")
        .acting_as(&user)
        .from("/admin/experiences/create")
        .form([
            ("role", "Backend Engineer"),
            ("organization", "Acme"),
            ("summary", "Builds APIs."),
            ("started_on", "2026-11-01"),
            ("ended_on", "2026-01-01"),
        ])
        .await
        .assert_redirect_back_with_errors(&["ended_on"]);

    Ok(())
}

#[laravel::test]
async fn a_project_is_added_with_a_screenshot(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("public")?;
    let user = admin().await?;

    app.post("/admin/projects")
        .acting_as(&user)
        .attach("image_file", Attachment::fake_image("screenshot.png", 1280, 800))
        .form([
            ("slug", "New-Project"),
            ("name", "New project"),
            ("summary", "Does a thing."),
            ("tags", "Rust, React"),
            ("url", ""),
            ("repo_url", "https://github.com/GPadaka19/new-project"),
            ("position", "0"),
            ("remove_image", "0"),
        ])
        .await
        .assert_redirect_to("/admin/projects");

    let project = Project::query()
        .filter(Project::slug.eq("new-project"))
        .first_or_fail()
        .await?;
    let image = project.image.clone().expect("the screenshot was saved");
    assert!(image.starts_with("/storage/projects/"));
    disk.assert_exists(image.trim_start_matches("/storage/")).await;

    app.get("/")
        .await
        .assert_inertia()
        .equals("projects.0.slug", "new-project")
        .equals("projects.0.url", json!(null));

    app.post(format!("/admin/projects/{}", project.id))
        .acting_as(&user)
        .form([
            ("_method", "put"),
            ("slug", "new-project"),
            ("name", "Renamed project"),
            ("summary", "Does a thing."),
            ("tags", ""),
            ("position", "2"),
            ("remove_image", "1"),
        ])
        .await
        .assert_redirect_to("/admin/projects");

    let project = Project::find(project.id).await?.expect("the project still exists");
    assert_eq!(project.name, "Renamed project");
    assert_eq!(project.image, None);
    assert!(project.tags.is_empty());
    disk.assert_missing(image.trim_start_matches("/storage/")).await;

    Ok(())
}

#[laravel::test]
async fn a_project_gets_more_screenshots_and_loses_one(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("public")?;
    let user = admin().await?;
    let project = Project::query()
        .filter(Project::slug.eq("fintrack"))
        .first_or_fail()
        .await?;
    let form = [
        ("_method", "put"),
        ("slug", "fintrack"),
        ("name", "Fintrack"),
        ("summary", "Personal finance PWA."),
        ("tags", ""),
        ("position", "3"),
    ];

    app.post(format!("/admin/projects/{}", project.id))
        .acting_as(&user)
        .attach("gallery_files[]", Attachment::fake_image("dashboard.png", 1280, 800))
        .attach("gallery_files[]", Attachment::fake_image("budgets.png", 1280, 800))
        .form(form)
        .await
        .assert_redirect_to("/admin/projects");

    let project = Project::find(project.id).await?.expect("the project still exists");
    assert_eq!(project.gallery.len(), 2);
    let (first, second) = (project.gallery[0].clone(), project.gallery[1].clone());
    disk.assert_exists(first.trim_start_matches("/storage/")).await;
    assert_eq!(project.image.as_deref(), Some("/images/projects/fintrack.webp"));

    app.get("/projects/fintrack")
        .await
        .assert_inertia()
        .equals("project.gallery", json!([first, second]));

    app.post(format!("/admin/projects/{}", project.id))
        .acting_as(&user)
        .form([form.as_slice(), &[("remove_gallery[]", first.as_str())]].concat())
        .await
        .assert_redirect_to("/admin/projects");

    let project = Project::find(project.id).await?.expect("the project still exists");
    assert_eq!(project.gallery.as_slice(), std::slice::from_ref(&second));
    disk.assert_missing(first.trim_start_matches("/storage/")).await;
    disk.assert_exists(second.trim_start_matches("/storage/")).await;

    Ok(())
}

#[laravel::test]
async fn project_slugs_are_unique(app: Application) -> laravel::Result<()> {
    let user = admin().await?;

    app.post("/admin/projects")
        .acting_as(&user)
        .from("/admin/projects/create")
        .form([
            ("slug", "fintrack"),
            ("name", "Another Fintrack"),
            ("summary", "Duplicate."),
            ("position", "0"),
        ])
        .await
        .assert_redirect_back_with_errors(&["slug"]);

    Ok(())
}

#[laravel::test]
async fn deleting_a_project_keeps_the_shipped_screenshots(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    let project = Project::query()
        .filter(Project::slug.eq("fintrack"))
        .first_or_fail()
        .await?;

    app.delete(format!("/admin/projects/{}", project.id))
        .acting_as(&user)
        .await
        .assert_redirect_to("/admin/projects");

    assert!(Project::find(project.id).await?.is_none());
    assert!(std::path::Path::new("public/images/projects/fintrack.webp").exists());

    Ok(())
}

#[laravel::test]
async fn an_achievement_is_added(app: Application) -> laravel::Result<()> {
    let user = admin().await?;

    app.post("/admin/achievements")
        .acting_as(&user)
        .form([("title", "Finalist · Hackathon 2026"), ("achieved_on", "2026-12-01")])
        .await
        .assert_redirect_to("/admin/achievements");

    assert_eq!(Achievement::query().count().await?, 4);

    app.get("/")
        .await
        .assert_inertia()
        .equals("achievements.0.title", "Finalist · Hackathon 2026")
        .equals("achievements.0.date", "Dec 2026");

    Ok(())
}
