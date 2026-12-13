use laravel::http::client::{self, Attachment};
use laravel::model::{create, update};
use laravel::storage;
use laravel::testing::prelude::*;
use laravel::url;
use serde_json::json;

use app::http::handlers::cv;
use app::models::{CvRequest, Profile, User};

/// A minimal file that passes the `mimes("pdf")` check, which looks at the contents.
const PDF: &[u8] = b"%PDF-1.4\n1 0 obj << /Type /Catalog >> endobj\ntrailer << /Root 1 0 R >>\n%%EOF\n";

async fn with_cv() -> laravel::Result<()> {
    storage::disk("local")?.put("cv/current.pdf", PDF).await?;
    let mut profile = Profile::current().await?;
    update!(profile {
        cv_path: Some("cv/current.pdf".to_string()),
        cv_uploaded_at: Some(laravel::now()),
    })
    .await?;

    Ok(())
}

fn turnstile_says(success: bool) -> client::HttpFake {
    client::fake()
        .with(
            "challenges.cloudflare.com/*",
            json!({ "success": success, "error-codes": if success { json!([]) } else { json!(["invalid-input-response"]) } }),
        )
        .with("api.telegram.org/*", json!({ "ok": true }))
}

fn request_form(turnstile: &str) -> Vec<(&'static str, String)> {
    vec![
        ("name", "Rina Hartono".to_string()),
        ("email", "Rina@Example.com".to_string()),
        ("organization", "Acme".to_string()),
        ("purpose", "hiring".to_string()),
        ("message", "We're hiring a backend engineer.".to_string()),
        ("turnstile", turnstile.to_string()),
    ]
}

#[laravel::test]
async fn the_form_shows_when_there_is_a_cv(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    with_cv().await?;

    app.get("/cv")
        .await
        .assert_inertia()
        .component("Cv")
        .equals("available", true)
        .equals("site_key", "1x00000000000000000000AA")
        .has_count("purposes", 5)
        .equals("profile.cv_available", true);

    app.get("/cv")
        .await
        .assert_head()
        .title("Download my CV · Gusti Padaka")
        .has("robots");
    app.get("/").await.assert_inertia().equals("profile.cv_available", true);

    Ok(())
}

#[laravel::test]
async fn without_a_cv_the_form_is_off(app: Application) {
    app.get("/cv").await.assert_inertia().equals("available", false);
    app.get("/")
        .await
        .assert_inertia()
        .equals("profile.cv_available", false);
}

#[laravel::test]
async fn a_checked_request_gets_a_download_link_and_a_telegram_message(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    with_cv().await?;
    let http = turnstile_says(true);

    app.post("/cv")
        .form(request_form("token-from-widget"))
        .follow_redirects()
        .await
        .assert_inertia()
        .component("Cv")
        .flash("cv.name", "Rina Hartono")
        .has_flash("cv.url");

    let request = CvRequest::query().first_or_fail().await?;
    assert_eq!(request.email, "rina@example.com");
    assert_eq!(request.purpose_label(), "Hiring for a full-time role or internship");
    assert_eq!(request.downloaded_at, None);

    http.assert_sent(|sent| {
        sent.url().contains("turnstile/v0/siteverify")
            && sent.data()["response"] == "token-from-widget"
            && sent.data()["secret"] == "1x0000000000000000000000000000000AA"
    });

    // The message goes out in the background, after the response...
    for _ in 0..50 {
        if http.sent().iter().any(|sent| sent.url().contains("api.telegram.org")) {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(20)).await;
    }
    http.assert_sent(|sent| {
        let text = sent.data()["text"].as_str().unwrap_or_default().to_string();
        sent.url() == "https://api.telegram.org/bottest-token/sendMessage"
            && sent.data()["chat_id"] == "42"
            && text.contains("Rina Hartono")
            && text.contains("rina@example.com")
            && text.contains("Organization: Acme")
            && text.contains("Purpose: Hiring for a full-time role or internship")
            && text.contains("We're hiring a backend engineer.")
    });

    Ok(())
}

#[laravel::test]
async fn a_refused_bot_check_records_nothing(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    with_cv().await?;
    let _http = turnstile_says(false);

    app.post("/cv")
        .from("/cv")
        .form(request_form("bad-token"))
        .await
        .assert_redirect_back_with_errors(&["turnstile"]);

    assert_eq!(CvRequest::query().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn a_missing_token_never_reaches_cloudflare(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    with_cv().await?;
    let http = turnstile_says(true);

    app.post("/cv")
        .from("/cv")
        .form(request_form(""))
        .await
        .assert_redirect_back_with_errors(&["turnstile"]);

    http.assert_sent_count(0);
    assert_eq!(CvRequest::query().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn the_form_is_validated_before_the_bot_check(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    with_cv().await?;
    let http = turnstile_says(true);

    app.post("/cv")
        .from("/cv")
        .form([
            ("name", ""),
            ("email", "not-an-email"),
            ("purpose", "spam"),
            ("turnstile", "token"),
        ])
        .await
        .assert_redirect_back_with_errors(&["name", "email", "organization", "purpose", "message"]);

    http.assert_sent_count(0);

    Ok(())
}

#[laravel::test]
async fn requests_are_refused_while_there_is_no_cv(app: Application) -> laravel::Result<()> {
    let _http = turnstile_says(true);

    app.post("/cv")
        .from("/cv")
        .form(request_form("token"))
        .await
        .assert_redirect_back_with_errors(&["form"]);

    assert_eq!(CvRequest::query().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn one_network_gets_ten_requests_an_hour(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    with_cv().await?;
    let _http = turnstile_says(true);

    for _ in 0..10 {
        app.post("/cv")
            .form(request_form("token"))
            .await
            .assert_redirect_to("/cv");
    }

    app.post("/cv")
        .from("/cv")
        .form(request_form("token"))
        .await
        .assert_redirect_back_with_errors(&["form"]);

    assert_eq!(CvRequest::query().count().await?, 10);

    Ok(())
}

async fn a_request() -> laravel::Result<CvRequest> {
    create!(CvRequest {
        name: "Rina Hartono",
        email: "rina@example.com",
        purpose: "freelance",
    })
    .await
}

#[laravel::test]
async fn the_signed_link_downloads_the_cv(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    with_cv().await?;
    let request = a_request().await?;
    let link = url::temporary_signed_route(cv::download, 15.minutes(), &request)?;

    app.get(&link)
        .await
        .assert_ok()
        .assert_header_contains("content-disposition", "attachment")
        .assert_header_contains("content-disposition", "Gusti Padaka CV.pdf");

    let request = CvRequest::find(request.id).await?.expect("the request is still there");
    assert!(request.downloaded_at.is_some());

    Ok(())
}

#[laravel::test]
async fn the_download_needs_a_valid_unexpired_signature(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    with_cv().await?;
    let request = a_request().await?;

    app.get(format!("/cv/download/{}", request.id)).await.assert_forbidden();

    let link = url::temporary_signed_route(cv::download, 15.minutes(), &request)?;
    app.travel(16.minutes());
    app.get(&link).await.assert_forbidden();

    Ok(())
}

async fn admin() -> laravel::Result<User> {
    create!(User {
        name: "Gusti Padaka",
        email: "admin@example.com",
        password: "correct horse battery",
    })
    .await
}

#[laravel::test]
async fn the_admin_uploads_and_replaces_the_cv(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let user = admin().await?;

    app.post("/admin/cv")
        .acting_as(&user)
        .attach("cv_file", Attachment::from_data(PDF, "my-cv.pdf"))
        .await
        .assert_redirect_to("/admin/cv");

    let first = Profile::current().await?.cv_path.expect("the CV was saved");
    assert!(first.starts_with("cv/"));
    disk.assert_exists(&first).await;

    app.post("/admin/cv")
        .acting_as(&user)
        .attach("cv_file", Attachment::from_data(PDF, "my-cv-2026.pdf"))
        .await
        .assert_redirect_to("/admin/cv");

    let second = Profile::current().await?.cv_path.expect("the new CV was saved");
    assert_ne!(first, second);
    disk.assert_exists(&second).await;
    disk.assert_missing(&first).await;

    app.get("/admin/cv/file").acting_as(&user).await.assert_ok();

    app.delete("/admin/cv")
        .acting_as(&user)
        .await
        .assert_redirect_to("/admin/cv");
    assert_eq!(Profile::current().await?.cv_path, None);
    disk.assert_missing(&second).await;

    Ok(())
}

#[laravel::test]
async fn only_pdfs_are_accepted(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let user = admin().await?;

    app.post("/admin/cv")
        .acting_as(&user)
        .from("/admin/cv")
        .attach("cv_file", Attachment::fake_image("cv.png", 800, 1100))
        .await
        .assert_redirect_back_with_errors(&["cv_file"]);

    assert_eq!(Profile::current().await?.cv_path, None);

    Ok(())
}

#[laravel::test]
async fn the_admin_sees_and_deletes_requests(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    let request = a_request().await?;

    app.get("/admin/cv")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("admin/Cv")
        .equals("uploaded_at", serde_json::Value::Null)
        .has_count("requests", 1)
        .equals("requests.0.purpose", "A freelance or contract project");

    app.delete(format!("/admin/cv/requests/{}", request.id))
        .acting_as(&user)
        .await
        .assert_redirect_to("/admin/cv");

    assert!(CvRequest::find(request.id).await?.is_none());

    Ok(())
}

#[laravel::test]
async fn guests_cannot_reach_the_admin_cv(app: Application) {
    app.get("/admin/cv").await.assert_redirect_to("/admin/login");
    app.get("/admin/cv/file").await.assert_redirect_to("/admin/login");
}
