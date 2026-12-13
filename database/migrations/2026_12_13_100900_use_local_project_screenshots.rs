//! Project screenshots ship with the app under public/images/projects, like the other covers, instead of
//! living as admin uploads. Shift Master's uploads are replaced on purpose; LaborLex gets the screenshots
//! of its interface, taken against a stand-in backend now that its Qdrant and LLM are shut down.

use laravel::db::{self, Transaction, col, values};
use serde_json::json;

pub async fn migrate(_tx: &mut Transaction<'_>) -> laravel::Result<()> {
    let now = laravel::now();

    db::table("projects")
        .filter(col("slug").eq("shift-master"))
        .update(values! {
            image: "/images/projects/shiftmaster.webp",
            gallery: json!(["/images/projects/shiftmaster-roster.webp"]),
            updated_at: now.clone(),
        })
        .await?;

    db::table("projects")
        .filter(col("slug").eq("laborlex-ai"))
        .filter(col("image").is_null())
        .update(values! {
            image: "/images/projects/laborlex.webp",
            gallery: json!([
                "/images/projects/laborlex-contract.webp",
                "/images/projects/laborlex-home.webp",
            ]),
            updated_at: now,
        })
        .await?;

    Ok(())
}
