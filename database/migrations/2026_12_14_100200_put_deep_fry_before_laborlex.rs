//! Projects run newest first, and Deep Fry (August 2026) is newer than LaborLex (July 2026), so it moves ahead of
//! the thesis.

use laravel::db::{self, Transaction, col, values};

pub async fn migrate(_tx: &mut Transaction<'_>) -> laravel::Result<()> {
    let now = laravel::now();

    // Only the current positions move, so an order set in the admin area since then stays.
    for (slug, current, moved) in [("deep-fry", 3, 2), ("laborlex-ai", 2, 3)] {
        db::table("projects")
            .filter(col("slug").eq(slug))
            .filter(col("position").eq(current))
            .update(values! { position: moved, updated_at: now.clone() })
            .await?;
    }

    Ok(())
}
