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

    route.fallback(async || laravel::abort(404));
}
