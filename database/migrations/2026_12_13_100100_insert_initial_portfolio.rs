//! The content the site launched with, so a new database shows a full page before anything is edited
//! in the admin area.

use laravel::db::{self, Transaction, values};
use laravel::time::civil::date;
use serde_json::json;

pub async fn migrate(_tx: &mut Transaction<'_>) -> laravel::Result<()> {
    let now = laravel::now();

    db::table("profiles")
        .insert(values! {
            name: "Gusti Padaka",
            role: "Full-stack web developer",
            tagline: "I build web apps end to end, from the interface people click to the server it runs on.",
            location: "South Jakarta, Indonesia",
            email: "gustipadaka19@gmail.com",
            github_url: "https://github.com/GPadaka19",
            linkedin_url: "https://www.linkedin.com/in/gustipadaka",
            about: "I'm an informatics student who likes owning the whole stack: React and TypeScript in front, \
                    Node.js and PostgreSQL behind it, and the VPS, Docker and CI/CD that keep it all running.\n\n\
                    Right now I keep Universitas Amikom's computer labs running as student staff, and build and \
                    host the official website for Versequest's game. Before that I introduced AWS cloud computing \
                    to students and teachers across 10 provinces.",
            created_at: now.clone(),
            updated_at: now.clone(),
        })
        .await?;

    let focus_areas = [
        ("Web development", "Modern, responsive web apps with React, TypeScript and current frameworks."),
        ("Infrastructure", "Self-hosted VPS, Docker and CI/CD pipelines for automated deploys."),
        ("Blockchain", "Smart contracts and Web3 for verifiable, transparent records."),
        ("AI and machine learning", "Computer vision models, from coursework to my thesis."),
    ];
    let rows: Vec<_> = focus_areas
        .iter()
        .zip(1..)
        .map(|((title, description), position): (&(&str, &str), i32)| {
            values! { title: *title, description: *description, position: position, created_at: now.clone(), updated_at: now.clone() }
        })
        .collect();
    db::table("focus_areas").insert(rows).await?;

    let experiences = [
        (
            "Student Staff, UPT Lab",
            "Universitas Amikom Yogyakarta",
            "Keep the computer labs ready for every class: room setup on schedule, live help for students and \
             lecturers, and preventive maintenance between semesters.",
            json!(["Technical support", "Hardware", "Maintenance"]),
            date(2025, 10, 1),
            None,
        ),
        (
            "Full-Stack Web Developer",
            "Versequest",
            "Freelance, remote. Design and build the game's official website, run the VPS for self-hosted Git \
             (Forgejo), and maintain CI/CD for automated deploys.",
            json!(["React", "TypeScript", "Node.js", "PostgreSQL", "Git"]),
            date(2025, 5, 1),
            None,
        ),
        (
            "Cloud Computing Student",
            "Bangkit Academy",
            "Intensive cloud track led by Google, Tokopedia, Gojek and Traveloka: cloud services, CI/CD and \
             infrastructure, applied in hands-on projects.",
            json!(["Vue.js", "Express.js", "MongoDB", "AWS", "Docker"]),
            date(2024, 9, 1),
            Some(date(2025, 1, 1)),
        ),
        (
            "Master Trainer",
            "Yayasan Sagasitas Indonesia",
            "Introduced AWS cloud computing to 100,000+ students and teachers in 10 provinces, led 15+ trainers, \
             and partnered with 30+ schools on programs with AWS Indonesia.",
            json!(["AWS", "Public speaking", "Training"]),
            date(2021, 5, 1),
            Some(date(2025, 2, 1)),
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

    let projects = [
        (
            "shift-master",
            "Shift Master",
            "Internal PWA that runs a campus lab: real-time Google Sheets sync and a floor-by-floor dashboard of \
             where staff are.",
            json!(["Next.js", "TypeScript", "PWA", "Google Sheets API"]),
            None,
            None,
            "/images/projects/shiftmaster.webp",
        ),
        (
            "pothole-detection",
            "Pothole Detection System",
            "Finds road potholes in images and video with YOLOv8. Started as coursework, now growing into my \
             thesis.",
            json!(["Python", "YOLOv8", "FastAPI", "React"]),
            Some("https://pothole.gpadaka.com/"),
            Some("https://github.com/GPadaka19/D20-FE"),
            "/images/projects/pothole.webp",
        ),
        (
            "certify-nft",
            "Certify-NFT",
            "Event platform that issues NFT certificates: verifiable, automated and linked to each attendee.",
            json!(["Solidity", "Ether.js", "IPFS"]),
            Some("https://certify.nft.gpadaka.com/"),
            None,
            "/images/projects/certify-nft.webp",
        ),
        (
            "fintrack",
            "Fintrack",
            "Personal finance PWA for tracking expenses and budgets, with a live dashboard of where the money goes.",
            json!(["React", "TanStack Query", "Google OAuth"]),
            Some("https://fintrack.gpadaka.com/"),
            None,
            "/images/projects/fintrack.webp",
        ),
    ];
    let rows: Vec<_> = projects
        .into_iter()
        .zip(1..)
        .map(|((slug, name, summary, tags, url, repo_url, image), position): (_, i32)| {
            values! {
                slug: slug,
                name: name,
                summary: summary,
                tags: tags,
                url: url,
                repo_url: repo_url,
                image: image,
                position: position,
                created_at: now.clone(),
                updated_at: now.clone(),
            }
        })
        .collect();
    db::table("projects").insert(rows).await?;

    let achievements = [
        ("Merit Winner, Information Systems · AMICTA 2025", date(2025, 7, 1)),
        ("3rd Place, AI and IoT · AMICTA 2024", date(2024, 7, 1)),
        ("1st Place, Environmental Documentary Film · DLH Sleman 2020", date(2020, 7, 1)),
    ];
    let rows: Vec<_> = achievements
        .into_iter()
        .map(|(title, achieved_on)| values! { title: title, achieved_on: achieved_on, created_at: now.clone(), updated_at: now.clone() })
        .collect();
    db::table("achievements").insert(rows).await?;

    Ok(())
}
