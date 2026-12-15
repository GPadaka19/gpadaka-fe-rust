use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct Sentry {
    #[env("SENTRY_DSN")]
    pub dsn: Option<String>,
}

/// Cloudflare Turnstile, which keeps bots off the CV request form. Create a widget in the Cloudflare
/// dashboard (Turnstile → Add widget) for the site's domain.
#[derive(Debug, Clone, Section)]
pub struct Turnstile {
    /// The widget's site key, which the browser sees.
    #[env("TURNSTILE_SITE_KEY")]
    pub site_key: Option<String>,
    /// The widget's secret key, which only the server uses to check a visitor's token.
    #[env("TURNSTILE_SECRET_KEY")]
    pub secret_key: Option<String>,
}

impl Turnstile {
    pub fn is_configured(&self) -> bool {
        self.site_key.as_deref().is_some_and(|key| !key.is_empty())
            && self.secret_key.as_deref().is_some_and(|key| !key.is_empty())
    }
}

/// Google Analytics 4, which counts visits to the public site. The measurement ID (`G-…`) is on the
/// property's web data stream (Admin → Data streams). Without it, no tag loads.
#[derive(Debug, Clone, Section)]
pub struct GoogleAnalytics {
    #[env("GOOGLE_ANALYTICS_ID")]
    pub measurement_id: Option<String>,
}

/// The Telegram bot that tells the site's owner when someone downloads the CV. Without both values,
/// no message is sent.
#[derive(Debug, Clone, Section)]
pub struct Telegram {
    /// The token @BotFather gives the bot.
    #[env("TELEGRAM_BOT_TOKEN")]
    pub bot_token: Option<String>,
    /// The chat the bot writes to: your own chat with the bot, or a group it's in.
    #[env("TELEGRAM_CHAT_ID")]
    pub chat_id: Option<String>,
}
