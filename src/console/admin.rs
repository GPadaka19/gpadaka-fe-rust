use laravel::console::{Console, command};
use laravel::model::{create, update};

use crate::models::User;

/// Create the admin account, or reset its name and password if the email already has one.
///
/// It asks for anything missing. To run it without a terminal, pass `--email` and set the password
/// in the `ADMIN_PASSWORD` environment variable, so it never shows up in the shell history.
#[command("admin:user")]
pub async fn admin_user(
    console: &mut Console,
    /// The email address to log in with.
    #[arg(long)]
    email: Option<String>,
    /// The name shown in the admin area.
    #[arg(long, default_value = "Gusti Padaka")]
    name: String,
) -> laravel::Result<()> {
    let email = match email {
        Some(email) => email,
        None => console.ask("Email address").required(true).await?,
    }
    .trim()
    .to_lowercase();

    let password = match std::env::var("ADMIN_PASSWORD") {
        Ok(password) if !password.is_empty() => password,
        _ => {
            console
                .password("Password (at least 12 characters)")
                .required(true)
                .await?
        }
    };

    if !email.contains('@') {
        console.error("That doesn't look like an email address.");
        return Ok(());
    }

    if password.chars().count() < 12 {
        console.error("The password needs at least 12 characters.");
        return Ok(());
    }

    match User::query().filter(User::email.eq(&email)).first().await? {
        Some(mut user) => {
            update!(user {
                name: &name,
                password: &password
            })
            .await?;
            console.success(format!("Updated the admin account for {email}."));
        }
        None => {
            create!(User {
                name: &name,
                email: &email,
                password: &password,
                email_verified_at: laravel::now(),
            })
            .await?;
            console.success(format!("Created the admin account for {email}."));
        }
    }

    Ok(())
}
