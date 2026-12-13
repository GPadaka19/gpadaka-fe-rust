//! The public contact address is hello@gpadaka.com, which Cloudflare Email Routing forwards to Gusti's inbox.

use laravel::db::{self, Transaction, col, values};

pub async fn migrate(_tx: &mut Transaction<'_>) -> laravel::Result<()> {
    // Only the launch address is replaced, so an address already changed in the admin area stays.
    db::table("profiles")
        .filter(col("email").eq("gustipadaka19@gmail.com"))
        .update(values! {
            email: "hello@gpadaka.com",
            updated_at: laravel::now(),
        })
        .await?;

    Ok(())
}
