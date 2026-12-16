//! An experience can show its certificates. The campus gave one certificate, with its assessment sheet, for the
//! whole stay from November 2025 to August 2026, so UPT Lab and UPT Studio share it.

use laravel::db::{self, Transaction, col, values};
use serde_json::json;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("experiences", |table| {
            table.jsonb("certificates").default("[]");
        })
        .await?;

    for role in ["Student Staff, UPT Lab", "Student Staff, UPT Studio"] {
        db::table("experiences")
            .filter(col("role").eq(role))
            .filter(col("organization").eq("Universitas Amikom Yogyakarta"))
            .update(values! {
                certificates: json!([
                    "/images/certificates/upt-student-staff.webp",
                    "/images/certificates/upt-student-staff-assessment.webp",
                ]),
                updated_at: laravel::now(),
            })
            .await?;
    }

    Ok(())
}
