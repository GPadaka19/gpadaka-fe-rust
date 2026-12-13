use laravel::foundation::ApplicationBuilder;
use laravel::head::{Head, OgImage, OgType, Robots, TwitterCard};
use laravel::{Application, inertia, model};

use crate::config::app::Admin;
use crate::http::middleware::HandleInertiaRequests;
use crate::models::User;
use crate::routes;

laravel::db::migrations!(fn migrations = "database/migrations");

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(migrations())
        .with_schema(laravel::db::schema!("database/schema"))
        .with_auth(|auth, _| {
            auth.session::<model::Users<User>>();
        })
        .with_routing(|routing, config| {
            let admin_domain = config
                .section::<Admin>()
                .domain
                .clone()
                .filter(|domain| !domain.is_empty());
            routing
                .web(move |route| routes::admin::routes(route, admin_domain.as_deref()))
                .web(routes::web::routes)
                .api(routes::api::routes)
                .channels(routes::channels::routes)
                .health("/up");
        })
        .with_head(|head, config| {
            head.defaults(
                Head::new()
                    .description("Gusti Padaka, business development & web developer in South Jakarta, Indonesia.")
                    .canonical()
                    .og_type(OgType::Website)
                    .og_site_name(&config.app.name)
                    .og_image(
                        OgImage::new("/images/og.png")
                            .alt("Gusti Padaka, business development & web developer")
                            .size(1200, 630),
                    )
                    .twitter_card(TwitterCard::SummaryLargeImage)
                    .theme_color("#1a4be0"),
            );
            head.errors(Head::new().robots([Robots::NoIndex, Robots::Follow]));
        })
        .with_middleware(|middleware, _| {
            // Only Coolify's Traefik can reach the container, so the proxy in front is always trusted.
            middleware.trust_proxies(["*"]);
            middleware.web(|web| {
                web.append(inertia::middleware(HandleInertiaRequests));
            });
        })
}

pub fn create() -> Application {
    configure().create()
}
