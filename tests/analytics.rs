use laravel::testing::prelude::*;
use serde_json::Value;

fn app_with_analytics() -> Application {
    app::testing::configure()
        .with_env("GOOGLE_ANALYTICS_ID", "G-TEST123")
        .with_env("ADMIN_DOMAIN", "admin.localhost")
        .create()
}

#[laravel::test(app = app_with_analytics)]
async fn public_pages_load_google_analytics(app: Application) {
    app.get("/")
        .await
        .assert_inertia()
        .equals("google_analytics_id", "G-TEST123");
    app.get("/cv")
        .await
        .assert_inertia()
        .equals("google_analytics_id", "G-TEST123");
}

#[laravel::test(app = app_with_analytics)]
async fn the_admin_area_is_not_measured(app: Application) {
    app.get("/admin/login")
        .header("host", "admin.localhost")
        .await
        .assert_inertia()
        .component("admin/Login")
        .equals("google_analytics_id", Value::Null);
}

fn app_with_analytics_on_one_host() -> Application {
    app::testing::configure()
        .with_env("GOOGLE_ANALYTICS_ID", "G-TEST123")
        .create()
}

#[laravel::test(app = app_with_analytics_on_one_host)]
async fn the_admin_area_is_not_measured_without_its_own_domain(app: Application) {
    app.get("/admin/login")
        .await
        .assert_inertia()
        .component("admin/Login")
        .equals("google_analytics_id", Value::Null);
    app.get("/")
        .await
        .assert_inertia()
        .equals("google_analytics_id", "G-TEST123");
}

#[laravel::test]
async fn without_a_measurement_id_no_tag_loads(app: Application) {
    app.get("/")
        .await
        .assert_inertia()
        .equals("google_analytics_id", Value::Null);
}

#[laravel::test]
async fn short_links_tell_google_analytics_where_a_visit_came_from(app: Application) {
    for (link, source, medium, campaign) in [
        ("/ig", "instagram", "social", "bio"),
        ("/wa", "whatsapp", "social", "profile"),
        ("/linkedin", "linkedin", "social", "profile"),
        ("/github", "github", "referral", "profile"),
        ("/email", "email", "email", "signature"),
    ] {
        app.get(link).await.assert_redirect_to(format!(
            "/?utm_source={source}&utm_medium={medium}&utm_campaign={campaign}"
        ));
    }

    // Instagram adds its own parameter to every link...
    app.get("/ig?fbclid=abc").await.assert_redirect();
}
