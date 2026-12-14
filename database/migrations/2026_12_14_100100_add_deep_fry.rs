//! Deep Fry, the write-filter dashboard Gusti built for UPT Lab, joins the projects after LaborLex. It only
//! runs on Windows editions that ship UWF, so its screenshots are recreations of the app's own windows.

use laravel::db::{self, Transaction, col, values};
use serde_json::json;

pub async fn migrate(_tx: &mut Transaction<'_>) -> laravel::Result<()> {
    let now = laravel::now();

    // Only the current positions move, so an order set in the admin area since then stays.
    for (slug, current, moved) in [("fintrack", 5, 6), ("certify-nft", 4, 5), ("pothole-detection", 3, 4)] {
        db::table("projects")
            .filter(col("slug").eq(slug))
            .filter(col("position").eq(current))
            .update(values! { position: moved, updated_at: now.clone() })
            .await?;
    }

    db::table("projects")
        .insert(values! {
            slug: "deep-fry",
            name: "Deep Fry",
            summary: "Internal tool for a campus lab: one dashboard that checks, locks and unlocks the Windows \
                      write filter on every PC in a lab, and restarts them.",
            description: Some(
                "Deep Fry is the internal tool UPT Lab, the campus lab unit at Universitas Amikom Yogyakarta, \
                 uses to control the Unified Write Filter (UWF) on its Windows lab PCs. With the filter on, a \
                 student PC throws away every change when it restarts, so staff turn it off only to install \
                 software or updates and turn it back on afterwards. Deep Fry lets them do that from one dashboard \
                 for a whole lab at once, such as the 70 PCs in Lab 2.4.4, instead of PC by PC.\n\n\
                 A WPF dashboard on the staff PC, at the lab's .90 address, scans the rest of the subnet, \
                 connects to a small client on every student PC, and lists each one with its connection and its \
                 filter state for the current and the next session. Staff pick one PC, several or the whole lab \
                 to lock, unlock or restart. Locking or unlocking never restarts a PC on its own: the restart is a \
                 separate, confirmed step, scheduled a few seconds out so the result reaches the dashboard \
                 first.\n\n\
                 Both sides are C# on .NET 8 and share a small newline-delimited JSON protocol over TCP, with \
                 heartbeats every two seconds and automatic reconnects, covered by a lifecycle regression suite. \
                 The client runs as an app or a Windows Service, opens its port only to the local subnet and runs \
                 nothing outside a short list of commands, and the dashboard sits behind a staff password. A \
                 simulation mode replays recorded uwfmgr output, so the whole flow can be tested on Windows \
                 editions without UWF.",
            ),
            tags: json!(["C#", ".NET", "WPF", "Windows UWF"]),
            repo_url: Some("https://github.com/GPadaka19/DeepFry"),
            image: Some("/images/projects/deepfry.webp"),
            gallery: json!([
                "/images/projects/deepfry-restart.webp",
                "/images/projects/deepfry-client.webp",
            ]),
            position: 3,
            created_at: now.clone(),
            updated_at: now,
        })
        .await?;

    Ok(())
}
