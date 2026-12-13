use laravel::http::client;
use laravel::task;
use serde_json::json;

use crate::config::services::Telegram;
use crate::models::CvRequest;

/// Tells the site's owner about a CV request, in the background so the visitor's download never waits
/// for Telegram. A failure is reported in the logs and doesn't affect the download.
pub fn notify_cv_request(telegram: &Telegram, cv_request: &CvRequest) -> laravel::Result<()> {
    let (Some(token), Some(chat_id)) = (
        telegram.bot_token.clone().filter(|token| !token.is_empty()),
        telegram.chat_id.clone().filter(|chat_id| !chat_id.is_empty()),
    ) else {
        return Ok(());
    };
    let text = message(cv_request);

    task::background(async move {
        client::post(format!("https://api.telegram.org/bot{token}/sendMessage"))
            .json(json!({
                "chat_id": chat_id,
                "text": text,
                "link_preview_options": { "is_disabled": true },
            }))
            .ensure_successful()
            .await?;

        Ok(())
    })
}

/// Plain text, so nothing a visitor types can be read as Telegram formatting.
fn message(cv_request: &CvRequest) -> String {
    let mut lines = vec![
        "New CV download request".to_string(),
        String::new(),
        format!("Name: {}", cv_request.name),
        format!("Email: {}", cv_request.email),
    ];
    if let Some(organization) = &cv_request.organization {
        lines.push(format!("Organization: {organization}"));
    }
    lines.push(format!("Purpose: {}", cv_request.purpose_label()));
    if let Some(note) = &cv_request.message {
        lines.push(String::new());
        lines.push(note.clone());
    }

    lines.join("\n")
}
