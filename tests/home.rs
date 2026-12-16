use laravel::testing::prelude::*;
use serde_json::json;

#[laravel::test]
async fn the_home_page_shows_the_portfolio(app: Application) {
    app.get("/")
        .await
        .assert_inertia()
        .component("Home")
        .equals("profile.name", "Gusti Padaka")
        .equals("experiences.0.role", "Business Development Executive")
        .equals("experiences.0.period", "Oct 2026 — Now")
        .equals("experiences.1.period", "Sep 2026 — Oct 2026")
        .equals("experiences.3.role", "Student Staff, UPT Lab")
        .equals("experiences.3.period", "Nov 2025 — Apr 2026")
        .equals("experiences.0.tags.2", "Web development")
        .equals("experiences.6.role", "Master Trainer")
        .equals("experiences.6.tags.1", "Program management")
        .has_count("profile.about", 4)
        .equals("achievements.2.date", "Jul 2020")
        .has_count("experiences", 7)
        .has_count("projects", 6)
        .equals("projects.1.slug", "deep-fry")
        .equals("projects.2.slug", "laborlex-ai")
        .has_count("achievements", 3);
}

#[laravel::test]
async fn lab_and_studio_share_their_certificate(app: Application) {
    let certificate = json!([
        "/images/certificates/upt-student-staff.webp",
        "/images/certificates/upt-student-staff-assessment.webp",
    ]);

    app.get("/")
        .await
        .assert_inertia()
        .equals("experiences.2.role", "Student Staff, UPT Studio")
        .equals("experiences.2.certificates", certificate.clone())
        .equals("experiences.3.role", "Student Staff, UPT Lab")
        .equals("experiences.3.certificates", certificate)
        .equals("experiences.0.certificates", json!([]));
}

#[laravel::test]
async fn the_home_page_is_ready_for_search_engines(app: Application) {
    app.get("/")
        .await
        .assert_head()
        .title("Gusti Padaka · Business development & web developer")
        .meta("og:type", "website")
        .meta(
            "description",
            "Business development & web developer in South Jakarta, Indonesia. \
             I connect what a product can do with the people who need it, and I can build it too.",
        )
        .has("og:image")
        .has("canonical")
        .schema("Person")
        .missing("robots");
}

#[laravel::test]
async fn unknown_pages_are_not_indexed(app: Application) {
    app.get("/missing").await.assert_not_found().assert_head().has("robots");
}
