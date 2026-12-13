//! The CV download: the file the admin uploads, and who asked for it through the form at /cv.

use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("profiles", |table| {
            table.string("cv_path").nullable();
            table.timestamp("cv_uploaded_at").nullable();
        })
        .await?;

    tx.schema()
        .create("cv_requests", |table| {
            table.id();
            table.string("name");
            table.string("email");
            table.string("organization").nullable();
            table.string("purpose");
            table.text("message").nullable();
            table.timestamp("downloaded_at").nullable();
            table.timestamps();
        })
        .await
}
