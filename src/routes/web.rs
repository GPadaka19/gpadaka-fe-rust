use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::head::Head;
use laravel::http::middleware::{LimitUploads, ValidateSignature};
use laravel::prelude::*;
use laravel::routing::{Action, resource};

use crate::http::handlers::admin::cv as admin_cv;
use crate::http::handlers::admin::{achievements, dashboard, experiences, focus_areas, profile, projects, sessions};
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

    route
        .with_head(Head::new().hidden_from_robots().title_template("%s · Admin"))
        .prefix("/admin")
        .group(|route| {
            route.middleware(RedirectIfAuthenticated).group(|route| {
                route.get("/login", sessions::create);
                route.post("/login", sessions::store);
            });

            route.middleware(Authenticate).group(|route| {
                route.get("/", dashboard::show);
                route.post("/logout", sessions::destroy);

                resource!(profile).single();
                resource!(experiences);
                resource!(projects).middleware_for([Action::Store, Action::Update], LimitUploads::megabytes(8));
                resource!(achievements);
                resource!(focus_areas);

                route.get("/cv", admin_cv::show);
                route
                    .post("/cv", admin_cv::store)
                    .middleware(LimitUploads::megabytes(8));
                route.delete("/cv", admin_cv::destroy);
                route.get("/cv/file", admin_cv::file);
                route.delete("/cv/requests/{cv_request}", admin_cv::destroy_request);
            });
        });

    route.fallback(async || laravel::abort(404));
}
