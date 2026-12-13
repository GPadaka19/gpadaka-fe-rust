//! The new Shift Master cover first shipped under the old cover's file name, and Cloudflare kept serving the
//! old image from that URL, so the cover gets a file name of its own.

use laravel::db::{self, Transaction, col, values};

pub async fn migrate(_tx: &mut Transaction<'_>) -> laravel::Result<()> {
    db::table("projects")
        .filter(col("slug").eq("shift-master"))
        .filter(col("image").eq("/images/projects/shiftmaster.webp"))
        .update(values! {
            image: "/images/projects/shiftmaster-jadwal.webp",
            updated_at: laravel::now(),
        })
        .await?;

    Ok(())
}
