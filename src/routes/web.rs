use laravel::http::middleware::ValidateSignature;
use laravel::prelude::*;

use crate::http::handlers::{cv, home, project, seo};

pub fn routes(route: &mut Router) {
    route.get("/", home::show);
    route.get("/projects/{project:slug}", project::show);
    route.get("/cv", cv::create);
    route.post("/cv", cv::store);
    route
        .get("/cv/download/{cv_request}", cv::download)
        .middleware(ValidateSignature);
    route.get("/robots.txt", seo::robots);
    route.get("/sitemap.xml", seo::sitemap);

    // Short links for profiles and signatures, so GA4 counts each visit under the place it came from...
    route.redirect("/ig", "/?utm_source=instagram&utm_medium=social&utm_campaign=bio");
    route.redirect("/wa", "/?utm_source=whatsapp&utm_medium=social&utm_campaign=profile");
    route.redirect(
        "/linkedin",
        "/?utm_source=linkedin&utm_medium=social&utm_campaign=profile",
    );
    route.redirect(
        "/github",
        "/?utm_source=github&utm_medium=referral&utm_campaign=profile",
    );
    route.redirect("/email", "/?utm_source=email&utm_medium=email&utm_campaign=signature");

    route.fallback(async || laravel::abort(404));
}
