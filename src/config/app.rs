use laravel::config::app::App;
use laravel::config::{self, Env, Section};

/// The site's name, in titles and Open Graph tags, without depending on `APP_NAME` being set: CI has no
/// `.env`, and a deploy that forgets the variable would otherwise call every page "· Laravel".
#[config::section]
fn app(env: &Env) -> App {
    let mut app = App::from_env(env);
    if env.get::<String>("APP_NAME").is_none_or(|name| name.trim().is_empty()) {
        app.name = "Gusti Padaka".to_owned();
    }

    app
}

/// The host the admin area lives on, like `admin.gpadaka.com`, so it can sit behind a network only its owner
/// reaches. Without one, the admin area answers on every host.
#[derive(Debug, Clone, Section)]
pub struct Admin {
    #[env("ADMIN_DOMAIN")]
    pub domain: Option<String>,
}
