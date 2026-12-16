use laravel::inertia::{self, Props, props};
use laravel::prelude::*;
use serde::Serialize;

use crate::config::app::Admin;
use crate::config::services::GoogleAnalytics;
use crate::models::User;

pub struct HandleInertiaRequests;

#[derive(Serialize)]
struct SignedInUser {
    name: String,
    email: String,
}

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let user: Option<User> = request.user().await?;

        Ok(props! {
            name => laravel::config().app.name.clone(),
            status => request.session().ok().and_then(|session| session.get::<String>("status")),
            user => user.map(|user| SignedInUser { name: user.name, email: user.email }),
            google_analytics_id => google_analytics_id(request),
        })
    }

    fn error_page(&self) -> Option<&str> {
        Some("Error")
    }

    fn configure(&self, config: inertia::Config) -> inertia::Config {
        config.encrypt_history(true)
    }
}

/// The GA4 measurement ID, on the public site only: the owner's visits to the admin area would skew the numbers.
fn google_analytics_id(request: &Request) -> Option<String> {
    let config = laravel::config();
    let in_admin = match config
        .section::<Admin>()
        .domain
        .as_deref()
        .filter(|domain| !domain.is_empty())
    {
        Some(domain) => request.host() == domain,
        None => request.resembles("admin") || request.resembles("admin/*"),
    };
    if in_admin {
        return None;
    }

    config
        .section::<GoogleAnalytics>()
        .measurement_id
        .clone()
        .filter(|id| !id.is_empty())
}
