//! LaborLex's screenshots were retaken full screen, so each shows the app's header and status, and they ship
//! under new file names because Cloudflare keeps serving an image from a URL it has already cached.

use laravel::db::{self, Transaction, col, values};
use serde_json::json;

pub async fn migrate(_tx: &mut Transaction<'_>) -> laravel::Result<()> {
    db::table("projects")
        .filter(col("slug").eq("laborlex-ai"))
        .filter(col("image").eq("/images/projects/laborlex.webp"))
        .update(values! {
            image: "/images/projects/laborlex-ask.webp",
            gallery: json!([
                "/images/projects/laborlex-screening.webp",
                "/images/projects/laborlex-welcome.webp",
            ]),
            updated_at: laravel::now(),
        })
        .await?;

    Ok(())
}
