//! Brings the experience list up to date with LinkedIn as of December 2026: the UPT Lab role ended in
//! April 2026, followed by UPT Studio and then PT Indolat Digital Teknologi.

use laravel::db::{self, Transaction, col, values};
use laravel::time::civil::date;
use serde_json::json;

pub async fn migrate(_tx: &mut Transaction<'_>) -> laravel::Result<()> {
    let now = laravel::now();

    // The launch entry had the wrong start month and no end, since the role was still going.
    db::table("experiences")
        .filter(col("role").eq("Student Staff, UPT Lab"))
        .filter(col("organization").eq("Universitas Amikom Yogyakarta"))
        .update(values! {
            summary: "Kept the computer labs ready for every class: room setup on schedule, live help for students \
                      and lecturers, and preventive maintenance between semesters, including a Threadripper \
                      workstation later turned into a GPU server for graduate students.",
            started_on: date(2025, 11, 1),
            ended_on: Some(date(2026, 4, 1)),
            updated_at: now.clone(),
        })
        .await?;

    let experiences = [
        (
            "Business Development Executive",
            "PT Indolat Digital Teknologi",
            "Partnerships and business growth for CBT Indolat, after starting on its sales team.",
            json!(["Partnerships", "Business development"]),
            date(2026, 10, 1),
            None,
        ),
        (
            "Sales Executive",
            "PT Indolat Digital Teknologi",
            "Sales for CBT Indolat in Jakarta, before moving into business development the next month.",
            json!(["Sales"]),
            date(2026, 9, 1),
            Some(date(2026, 10, 1)),
        ),
        (
            "Student Staff, UPT Studio",
            "Universitas Amikom Yogyakarta",
            "Moved over from UPT Lab to fill a staffing gap in the campus studio: set up cameras, Blackmagic \
             switchers, teleprompters, lighting and audio for live sessions, ran equipment lending, and helped \
             lecturers during classes.",
            json!(["Broadcasting", "Studio equipment", "Technical support"]),
            date(2026, 4, 1),
            Some(date(2026, 8, 1)),
        ),
    ];
    let rows: Vec<_> = experiences
        .into_iter()
        .map(|(role, organization, summary, tags, started_on, ended_on)| {
            values! {
                role: role,
                organization: organization,
                summary: summary,
                tags: tags,
                started_on: started_on,
                ended_on: ended_on,
                created_at: now.clone(),
                updated_at: now.clone(),
            }
        })
        .collect();
    db::table("experiences").insert(rows).await?;

    Ok(())
}
