use laravel::http::client;
use laravel::prelude::*;
use serde::Deserialize;

use crate::config::services::Turnstile;

const SITEVERIFY: &str = "https://challenges.cloudflare.com/turnstile/v0/siteverify";

#[derive(Deserialize)]
struct Verdict {
    success: bool,
    #[serde(default, rename = "error-codes")]
    error_codes: Vec<String>,
}

/// Whether Cloudflare accepts the token the widget gave the visitor. Each token works once.
///
/// Anything that stops the check (no secret key, Cloudflare unreachable, an answer that isn't JSON)
/// counts as a failed check, so the form fails closed and the visitor may simply try again.
pub async fn verify(turnstile: &Turnstile, token: &str, ip: &str) -> bool {
    let Some(secret) = turnstile.secret_key.as_deref().filter(|secret| !secret.is_empty()) else {
        tracing::warn!("TURNSTILE_SECRET_KEY isn't set, so no CV request can pass the bot check");
        return false;
    };
    if token.is_empty() {
        return false;
    }

    let verdict = client::post(SITEVERIFY)
        .form([("secret", secret), ("response", token), ("remoteip", ip)])
        .timeout(10.seconds())
        .await
        .and_then(|response| response.json::<Verdict>());

    match verdict {
        Ok(verdict) if verdict.success => true,
        Ok(verdict) => {
            tracing::info!(errors = ?verdict.error_codes, "Turnstile refused a CV request");
            false
        }
        Err(error) => {
            tracing::warn!(%error, "couldn't check a CV request with Turnstile");
            false
        }
    }
}
