use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::head::Head;
use laravel::http::middleware::LimitUploads;
use laravel::prelude::*;
use laravel::routing::{Action, resource};

use crate::http::handlers::admin::cv as admin_cv;
use crate::http::handlers::admin::{achievements, dashboard, experiences, focus_areas, profile, projects, sessions};

/// The admin area. With a domain, like `admin.gpadaka.com`, it answers only there, and `/admin` on every
/// other host is a 404; without one, as on a laptop, it answers on any host.
pub fn routes(route: &mut Router, domain: Option<&str>) {
    match domain {
        Some(domain) => {
            route.domain(domain).group(|route| {
                route.get("/", async || Redirect::to("/admin"));
                area(route);
            });
        }
        None => area(route),
    }
}

fn area(route: &mut Router) {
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
                // A cover and up to 10 more screenshots, each at most 4 MB.
                resource!(projects).middleware_for([Action::Store, Action::Update], LimitUploads::megabytes(48));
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
}
