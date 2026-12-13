//! Shift Master was rewritten as one Next.js app on PostgreSQL that builds the lab team's weekly roster,
//! so its entry now describes that app rather than the first version's Sheets dashboard.

use laravel::db::{self, Transaction, col, values};
use serde_json::json;

pub async fn migrate(_tx: &mut Transaction<'_>) -> laravel::Result<()> {
    let now = laravel::now();

    // Each field is replaced only while it still holds the launch text, so an edit made in the admin area stays.
    db::table("projects")
        .filter(col("slug").eq("shift-master"))
        .filter(col("summary").eq(
            "Internal PWA that runs a campus lab: real-time Google Sheets sync and a floor-by-floor dashboard of \
             where staff are.",
        ))
        .update(values! {
            summary: "Internal PWA a campus lab team runs its week on: rule-based weekly rosters, each person's \
                      shift for the day, and shift swaps.",
            tags: json!(["Next.js", "TypeScript", "PostgreSQL", "Google Sheets API"]),
            updated_at: now.clone(),
        })
        .await?;

    db::table("projects")
        .filter(col("slug").eq("shift-master"))
        .filter(col("description").eq(
            "Shift Master is the internal app behind a campus computer lab's daily operations. It syncs with \
             Google Sheets in real time, so the schedule the team already keeps there is what the app shows, \
             and a floor-by-floor dashboard shows how staff are spread across the building.\n\n\
             It's a PWA built with Next.js and TypeScript, so staff can install it on their phones. Because \
             it's an internal tool, there's no public demo.",
        ))
        .update(values! {
            description: "Shift Master is the internal app the student staff of UPT Lab, the campus lab unit where \
                          I worked, run their week on. Every Friday it drafts next week's roster from each \
                          person's weekly pattern and the team's rules, rotating people across floors and \
                          buildings, and admins adjust and publish it from a grid editor. Staff open it to see \
                          today's shift, their area and partner, and the class sessions in the labs around them.\n\n\
                          Class timetables and lab bookings still live in Google Sheets, so the app reads them \
                          from there and keeps the last good copy for when Sheets is down. During semester breaks \
                          it switches to the labs' maintenance agenda. Staff sign in with a PIN and can trade \
                          shifts with a colleague, with an admin approving the swap, and every change lands in an \
                          audit log.\n\n\
                          It's a single Next.js and TypeScript app on PostgreSQL that staff install on their \
                          phones as a PWA. Because it's an internal tool, there's no public demo.",
            updated_at: now,
        })
        .await?;

    Ok(())
}
