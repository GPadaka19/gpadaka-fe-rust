//! A project page can show more screenshots below its write-up, beside the one cover image the home page uses.

use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("projects", |table| {
            table.jsonb("gallery").default("[]");
        })
        .await?;

    Ok(())
}
