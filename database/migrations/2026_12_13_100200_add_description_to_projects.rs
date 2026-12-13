//! Each project gets a longer write-up, in Markdown, for its own page at /projects/{slug}.

use laravel::db::{self, Transaction, col, values};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("projects", |table| {
            table.text("description").nullable();
        })
        .await?;

    // Write-ups for the launch projects, which an edit in the admin area replaces...
    let descriptions = [
        (
            "shift-master",
            "Shift Master is the internal app behind a campus computer lab's daily operations. It syncs with \
             Google Sheets in real time, so the schedule the team already keeps there is what the app shows, \
             and a floor-by-floor dashboard shows how staff are spread across the building.\n\n\
             It's a PWA built with Next.js and TypeScript, so staff can install it on their phones. Because \
             it's an internal tool, there's no public demo.",
        ),
        (
            "pothole-detection",
            "Pothole Detection System finds potholes in road images and video with a YOLOv8 model. It started \
             as coursework and is growing into my thesis.\n\n\
             The model runs behind a FastAPI service written in Python, with a React front end, MongoDB for \
             storage and Docker for deployment.",
        ),
        (
            "certify-nft",
            "Certify-NFT is an event platform that issues certificates as NFTs. Issuing is automated, and each \
             certificate is linked to the person who earned it, so anyone can verify it.\n\n\
             The smart contracts are written in Solidity, the React front end talks to them through Ether.js, \
             and IPFS handles storage.",
        ),
        (
            "fintrack",
            "Fintrack is a personal finance PWA for tracking expenses and managing budgets. Its dashboard shows \
             where the money goes in real time, with interactive charts, and you sign in with Google.\n\n\
             It's built with React and TypeScript, fetches data with TanStack Query, and runs in Docker.",
        ),
    ];

    for (slug, description) in descriptions {
        db::table("projects")
            .filter(col("slug").eq(slug))
            .update(values! { description: description })
            .await?;
    }

    Ok(())
}
