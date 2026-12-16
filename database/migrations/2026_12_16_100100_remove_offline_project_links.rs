//! These sites are offline and their subdomains are gone, so the projects stop linking to them. Once one is back,
//! add its URL again in the admin area.

use laravel::db::{self, Transaction, col, values};

pub async fn migrate(_tx: &mut Transaction<'_>) -> laravel::Result<()> {
    for (slug, offline) in [
        ("pothole-detection", "https://pothole.gpadaka.com/"),
        ("certify-nft", "https://certify.nft.gpadaka.com/"),
        ("fintrack", "https://fintrack.gpadaka.com/"),
    ] {
        db::table("projects")
            .filter(col("slug").eq(slug))
            .filter(col("url").eq(offline))
            .update(values! { url: None::<String>, updated_at: laravel::now() })
            .await?;
    }

    Ok(())
}
