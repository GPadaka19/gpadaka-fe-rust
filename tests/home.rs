use laravel::testing::prelude::*;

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
        .equals("achievements.2.date", "Jul 2020")
        .has_count("experiences", 7)
        .has_count("projects", 4)
        .has_count("achievements", 3);
}

#[laravel::test]
async fn the_home_page_is_ready_for_search_engines(app: Application) {
    app.get("/")
        .await
        .assert_head()
        .title("Gusti Padaka · Full-stack web developer")
        .meta("og:type", "website")
        .has("description")
        .has("canonical")
        .schema("Person")
        .missing("robots");
}

#[laravel::test]
async fn unknown_pages_are_not_indexed(app: Application) {
    app.get("/missing").await.assert_not_found().assert_head().has("robots");
}
