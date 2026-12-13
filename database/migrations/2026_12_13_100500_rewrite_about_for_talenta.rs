//! Rewrites the introduction around the current job (business development, with some development on the
//! side), and puts TALENTA 2024, the program Gusti ran at
//! Yayasan Sagasitas, up front. The TALENTA figures are from the program's tracking sheet as of
//! 26 January 2025.

use laravel::db::{self, Transaction, col, values};
use serde_json::json;

pub async fn migrate(_tx: &mut Transaction<'_>) -> laravel::Result<()> {
    let now = laravel::now();

    db::table("profiles")
        .update(values! {
            role: "Business development & web developer",
            tagline: "I connect what a product can do with the people who need it, and I can build it too.",
            about: "I work where technology meets business. I'm a Business Development Executive at CBT Indolat in \
                    Jakarta, where I also pitch in on development. I joined the sales team in September 2026 and \
                    moved into partnerships a month later.\n\n\
                    Before that, at Yayasan Sagasitas, I ran TALENTA 2024, USAID and AWS's program to grow \
                    Indonesia's cloud talent, at 8 universities from UNPAD to IAIN Lhokseumawe. More than 63,000 \
                    students enrolled on AWS Skill Builder, and over 25,000 earned AWS badges.\n\n\
                    It built on nearly four years as a master trainer in AWS's CSR programs, teaching cloud \
                    computing basics to more than 100,000 people in 10 provinces: students from elementary school \
                    to university, teachers and principals, lecturers, community organizations, scouts, special \
                    needs schools and people with disabilities.\n\n\
                    I studied informatics at Universitas Amikom Yogyakarta, where I also kept the computer labs and \
                    broadcast studio running, and I still build web apps end to end, from the interface people \
                    click to the server it runs on.",
            updated_at: now.clone(),
        })
        .await?;

    db::table("experiences")
        .filter(col("role").eq("Business Development Executive"))
        .filter(col("organization").eq("PT Indolat Digital Teknologi"))
        .update(values! {
            summary: "Partnerships and business growth for CBT Indolat, after starting on its sales team, while also \
                      pitching in on the product's development.",
            tags: json!(["Partnerships", "Business development", "Web development"]),
            updated_at: now.clone(),
        })
        .await?;

    db::table("experiences")
        .filter(col("role").eq("Master Trainer"))
        .filter(col("organization").eq("Yayasan Sagasitas Indonesia"))
        .update(values! {
            summary: "In charge of the TALENTA 2024 project, USAID and AWS's cloud talent program, at 8 universities, \
                      from planning to weekly tracking of enrollment, attendance and badges: 63,000+ students \
                      enrolled on AWS Skill Builder and 25,000+ earned AWS badges, 82% of those who attended. In \
                      AWS's CSR programs, taught cloud computing basics to 100,000+ people in 10 provinces and led \
                      15+ trainers.",
            tags: json!(["AWS", "Program management", "Public speaking", "Training"]),
            updated_at: now.clone(),
        })
        .await?;

    Ok(())
}
