//! The portfolio's content. It lives here until the admin area stores it in the database; the shapes
//! match the props the `Home` page expects, so only the source changes then.

use serde::Serialize;

#[derive(Serialize)]
pub struct Portfolio {
    pub profile: Profile,
    pub focus: Vec<Focus>,
    pub experiences: Vec<Experience>,
    pub projects: Vec<Project>,
    pub achievements: Vec<Achievement>,
}

#[derive(Serialize)]
pub struct Profile {
    pub name: &'static str,
    pub role: &'static str,
    pub tagline: &'static str,
    pub location: &'static str,
    pub email: &'static str,
    pub github: &'static str,
    pub linkedin: &'static str,
    pub about: Vec<&'static str>,
}

#[derive(Serialize)]
pub struct Focus {
    pub title: &'static str,
    pub description: &'static str,
}

#[derive(Serialize)]
pub struct Experience {
    pub period: &'static str,
    pub role: &'static str,
    pub organization: &'static str,
    pub summary: &'static str,
    pub tags: Vec<&'static str>,
}

#[derive(Serialize)]
pub struct Project {
    pub slug: &'static str,
    pub name: &'static str,
    pub summary: &'static str,
    pub tags: Vec<&'static str>,
    pub url: Option<&'static str>,
    pub repo: Option<&'static str>,
    pub image: &'static str,
}

#[derive(Serialize)]
pub struct Achievement {
    pub date: &'static str,
    pub title: &'static str,
}

pub fn profile() -> Profile {
    Profile {
        name: "Gusti Padaka",
        role: "Full-stack web developer",
        tagline: "I build web apps end to end, from the interface people click to the server it runs on.",
        location: "Yogyakarta, Indonesia",
        email: "gustipadaka19@gmail.com",
        github: "https://github.com/GPadaka19",
        linkedin: "https://www.linkedin.com/in/gustipadaka",
        about: vec![
            "I'm an informatics student who likes owning the whole stack: React and TypeScript in front, Node.js and \
             PostgreSQL behind it, and the VPS, Docker and CI/CD that keep it all running.",
            "Right now I keep Universitas Amikom's computer labs running as student staff, and build and host the \
             official website for Versequest's game. Before that I introduced AWS cloud computing to students and \
             teachers across 10 provinces.",
        ],
    }
}

pub fn portfolio() -> Portfolio {
    Portfolio {
        profile: profile(),
        focus: vec![
            Focus {
                title: "Web development",
                description: "Modern, responsive web apps with React, TypeScript and current frameworks.",
            },
            Focus {
                title: "Infrastructure",
                description: "Self-hosted VPS, Docker and CI/CD pipelines for automated deploys.",
            },
            Focus {
                title: "Blockchain",
                description: "Smart contracts and Web3 for verifiable, transparent records.",
            },
            Focus {
                title: "AI and machine learning",
                description: "Computer vision models, from coursework to my thesis.",
            },
        ],
        experiences: vec![
            Experience {
                period: "Oct 2025 — Now",
                role: "Student Staff, UPT Lab",
                organization: "Universitas Amikom Yogyakarta",
                summary: "Keep the computer labs ready for every class: room setup on schedule, live help for students \
                          and lecturers, and preventive maintenance between semesters.",
                tags: vec!["Technical support", "Hardware", "Maintenance"],
            },
            Experience {
                period: "May 2025 — Now",
                role: "Full-Stack Web Developer",
                organization: "Versequest",
                summary: "Freelance, remote. Design and build the game's official website, run the VPS for self-hosted \
                          Git (Forgejo), and maintain CI/CD for automated deploys.",
                tags: vec!["React", "TypeScript", "Node.js", "PostgreSQL", "Git"],
            },
            Experience {
                period: "Sep 2024 — Jan 2025",
                role: "Cloud Computing Student",
                organization: "Bangkit Academy",
                summary: "Intensive cloud track led by Google, Tokopedia, Gojek and Traveloka: cloud services, CI/CD \
                          and infrastructure, applied in hands-on projects.",
                tags: vec!["Vue.js", "Express.js", "MongoDB", "AWS", "Docker"],
            },
            Experience {
                period: "May 2021 — Feb 2025",
                role: "Master Trainer",
                organization: "Yayasan Sagasitas Indonesia",
                summary: "Introduced AWS cloud computing to 100,000+ students and teachers in 10 provinces, led 15+ \
                          trainers, and partnered with 30+ schools on programs with AWS Indonesia.",
                tags: vec!["AWS", "Public speaking", "Training"],
            },
        ],
        projects: vec![
            Project {
                slug: "shift-master",
                name: "Shift Master",
                summary: "Internal PWA that runs a campus lab: real-time Google Sheets sync and a floor-by-floor \
                          dashboard of where staff are.",
                tags: vec!["Next.js", "TypeScript", "PWA", "Google Sheets API"],
                url: None,
                repo: None,
                image: "/images/projects/shiftmaster.webp",
            },
            Project {
                slug: "pothole-detection",
                name: "Pothole Detection System",
                summary: "Finds road potholes in images and video with YOLOv8. Started as coursework, now growing into \
                          my thesis.",
                tags: vec!["Python", "YOLOv8", "FastAPI", "React"],
                url: Some("https://pothole.gpadaka.com/"),
                repo: Some("https://github.com/GPadaka19/D20-FE"),
                image: "/images/projects/pothole.webp",
            },
            Project {
                slug: "certify-nft",
                name: "Certify-NFT",
                summary: "Event platform that issues NFT certificates: verifiable, automated and linked to each \
                          attendee.",
                tags: vec!["Solidity", "Ether.js", "IPFS"],
                url: Some("https://certify.nft.gpadaka.com/"),
                repo: None,
                image: "/images/projects/certify-nft.webp",
            },
            Project {
                slug: "fintrack",
                name: "Fintrack",
                summary: "Personal finance PWA for tracking expenses and budgets, with a live dashboard of where the \
                          money goes.",
                tags: vec!["React", "TanStack Query", "Google OAuth"],
                url: Some("https://fintrack.gpadaka.com/"),
                repo: None,
                image: "/images/projects/fintrack.webp",
            },
        ],
        achievements: vec![
            Achievement {
                date: "Jul 2025",
                title: "Merit Winner, Information Systems · AMICTA 2025",
            },
            Achievement {
                date: "Jul 2024",
                title: "3rd Place, AI and IoT · AMICTA 2024",
            },
            Achievement {
                date: "Jul 2020",
                title: "1st Place, Environmental Documentary Film · DLH Sleman 2020",
            },
        ],
    }
}
