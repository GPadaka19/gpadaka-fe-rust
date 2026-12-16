use laravel::head::schema::Person;
use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use serde::Serialize;

use crate::models::{Achievement, Experience, FocusArea, Profile, Project};

pub async fn show() -> laravel::Result<Page> {
    let profile = Profile::current().await?;
    let experiences = Experience::latest_first().await?;
    let projects = Project::ordered().await?;
    let achievements = Achievement::latest_first().await?;

    head::merge(
        Head::new()
            .exact_title(format!("{} · {}", profile.name, profile.role))
            .description(format!("{} in {}. {}", profile.role, profile.location, profile.tagline))
            .schema(
                Person::new()
                    .name(&profile.name)
                    .url(laravel::config().app.url.clone())
                    .same_as([&profile.github_url, &profile.linkedin_url])
                    .set("jobTitle", &profile.role)
                    .set("email", format!("mailto:{}", profile.email)),
            ),
    );

    Ok(inertia::render(
        "Home",
        props! {
            profile => ProfileProps::from(&profile),
            focus => FocusArea::ordered().await?,
            experiences => experiences.iter().map(ExperienceProps::from).collect::<Vec<_>>(),
            projects => projects.iter().map(ProjectCard::from).collect::<Vec<_>>(),
            achievements => achievements.iter().map(AchievementProps::from).collect::<Vec<_>>(),
        },
    ))
}

#[derive(Serialize)]
struct ProfileProps<'a> {
    name: &'a str,
    role: &'a str,
    tagline: &'a str,
    location: &'a str,
    email: &'a str,
    github_url: &'a str,
    linkedin_url: &'a str,
    resume_url: Option<&'a str>,
    cv_available: bool,
    about: Vec<&'a str>,
}

impl<'a> From<&'a Profile> for ProfileProps<'a> {
    fn from(profile: &'a Profile) -> Self {
        Self {
            name: &profile.name,
            role: &profile.role,
            tagline: &profile.tagline,
            location: &profile.location,
            email: &profile.email,
            github_url: &profile.github_url,
            linkedin_url: &profile.linkedin_url,
            resume_url: profile.resume_url.as_deref(),
            cv_available: profile.cv_path.is_some(),
            about: profile.paragraphs(),
        }
    }
}

#[derive(Serialize)]
struct ExperienceProps<'a> {
    id: u64,
    period: String,
    role: &'a str,
    organization: &'a str,
    summary: &'a str,
    tags: &'a [String],
    certificates: &'a [String],
}

impl<'a> From<&'a Experience> for ExperienceProps<'a> {
    fn from(experience: &'a Experience) -> Self {
        Self {
            id: experience.id,
            period: experience.period(),
            role: &experience.role,
            organization: &experience.organization,
            summary: &experience.summary,
            tags: &experience.tags,
            certificates: &experience.certificates,
        }
    }
}

#[derive(Serialize)]
struct AchievementProps<'a> {
    id: u64,
    date: String,
    title: &'a str,
}

impl<'a> From<&'a Achievement> for AchievementProps<'a> {
    fn from(achievement: &'a Achievement) -> Self {
        Self {
            id: achievement.id,
            date: achievement.achieved_on.strftime("%b %Y").to_string(),
            title: &achievement.title,
        }
    }
}

/// A project's card on the home page, without the write-up that only its own page shows...
#[derive(Serialize)]
struct ProjectCard<'a> {
    id: u64,
    slug: &'a str,
    name: &'a str,
    summary: &'a str,
    tags: &'a [String],
    url: Option<&'a str>,
    repo_url: Option<&'a str>,
    image: Option<&'a str>,
}

impl<'a> From<&'a Project> for ProjectCard<'a> {
    fn from(project: &'a Project) -> Self {
        Self {
            id: project.id,
            slug: &project.slug,
            name: &project.name,
            summary: &project.summary,
            tags: &project.tags,
            url: project.url.as_deref(),
            repo_url: project.repo_url.as_deref(),
            image: project.image.as_deref(),
        }
    }
}
