//! LaborLex AI, Gusti's thesis, joins the projects right after Shift Master. Pothole Detection no longer claims
//! to be growing into the thesis, since LaborLex is the thesis.

use laravel::db::{self, Transaction, col, values};
use serde_json::json;

pub async fn migrate(_tx: &mut Transaction<'_>) -> laravel::Result<()> {
    let now = laravel::now();

    // Only launch positions move, so an order set in the admin area stays.
    for (slug, launch, moved) in [("fintrack", 4, 5), ("certify-nft", 3, 4), ("pothole-detection", 2, 3)] {
        db::table("projects")
            .filter(col("slug").eq(slug))
            .filter(col("position").eq(launch))
            .update(values! { position: moved, updated_at: now.clone() })
            .await?;
    }

    db::table("projects")
        .insert(values! {
            slug: "laborlex-ai",
            name: "LaborLex AI",
            summary: "My thesis: an AI assistant that answers Indonesian labor-law questions from official \
                      regulations, citing each one, and screens employment contracts.",
            description: Some(
                "LaborLex AI is my thesis: an assistant for Indonesian employment law built on retrieval-augmented \
                 generation (RAG). It answers questions about workers' rights from 35 official regulations, from \
                 the Manpower Act and the Job Creation Law to the wage and social security rules, the Civil \
                 Service Law and the 2026 Domestic Workers Protection Law, and it cites the regulation behind \
                 every answer.\n\n\
                 When nothing in those regulations supports an answer, it says so instead of guessing, which keeps \
                 hallucinations down. It also screens employment contracts, uploaded as a PDF or a photo and read \
                 with OCR, and flags clauses that may break the rules, each with the regulation it conflicts \
                 with. The thesis then looks at where the private-sector labor rules and the civil service rules \
                 overlap.\n\n\
                 I collected the regulations from peraturan.go.id and BPK's regulation database, extracted and \
                 chunked the PDFs, and embedded them into Qdrant with Qwen3-Embedding. A FastAPI backend runs the \
                 RAG pipeline, written by hand rather than with LangChain chains, and streams answers from \
                 Qwen2.5-14B to a Streamlit front end. On a 40-question test set, the right regulation is in the \
                 top three results 95% of the time.",
            ),
            tags: json!(["Python", "FastAPI", "Qdrant", "RAG"]),
            position: 2,
            created_at: now.clone(),
            updated_at: now.clone(),
        })
        .await?;

    db::table("projects")
        .filter(col("slug").eq("pothole-detection"))
        .filter(col("summary").eq(
            "Finds road potholes in images and video with YOLOv8. Started as coursework, now growing into my \
             thesis.",
        ))
        .update(values! {
            summary: "Finds road potholes in images and video with YOLOv8. Started as coursework.",
            updated_at: now.clone(),
        })
        .await?;

    db::table("projects")
        .filter(col("slug").eq("pothole-detection"))
        .filter(col("description").eq(
            "Pothole Detection System finds potholes in road images and video with a YOLOv8 model. It started \
             as coursework and is growing into my thesis.\n\n\
             The model runs behind a FastAPI service written in Python, with a React front end, MongoDB for \
             storage and Docker for deployment.",
        ))
        .update(values! {
            description: "Pothole Detection System finds potholes in road images and video with a YOLOv8 model. \
                          It started as coursework.\n\n\
                          The model runs behind a FastAPI service written in Python, with a React front end, \
                          MongoDB for storage and Docker for deployment.",
            updated_at: now,
        })
        .await?;

    Ok(())
}
