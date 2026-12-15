// The shapes the Rust handlers send: models serialize with their column names.

export interface SharedProps {
    name: string;
    user: { name: string; email: string } | null;
    google_analytics_id: string | null;
    [key: string]: unknown;
}

export interface Profile {
    id: number;
    name: string;
    role: string;
    tagline: string;
    location: string;
    email: string;
    github_url: string;
    linkedin_url: string;
    resume_url: string | null;
    about: string;
}

export interface FocusArea {
    id: number;
    title: string;
    description: string;
    position: number;
}

export interface Experience {
    id: number;
    role: string;
    organization: string;
    summary: string;
    tags: string[];
    started_on: string;
    ended_on: string | null;
}

export interface Project {
    id: number;
    slug: string;
    name: string;
    summary: string;
    description: string | null;
    tags: string[];
    url: string | null;
    repo_url: string | null;
    image: string | null;
    gallery: string[];
    position: number;
}

export interface Achievement {
    id: number;
    title: string;
    achieved_on: string;
}

// The home page gets display-ready versions of some of them (src/http/handlers/home.rs).
export interface Portfolio {
    profile: Omit<Profile, 'id' | 'about'> & { about: string[]; cv_available: boolean };
    focus: FocusArea[];
    experiences: { id: number; period: string; role: string; organization: string; summary: string; tags: string[] }[];
    projects: Omit<Project, 'description' | 'position' | 'gallery'>[];
    achievements: { id: number; date: string; title: string }[];
}

// The project page (src/http/handlers/project.rs).
export interface Contact {
    name: string;
    email: string;
    github_url: string;
    linkedin_url: string;
    resume_url: string | null;
    cv_available: boolean;
}

export interface ProjectLink {
    slug: string;
    name: string;
}

export interface ProjectPage {
    profile: Contact;
    project: Omit<Project, 'id' | 'position' | 'description'> & { description_html: string | null };
    previous: ProjectLink | null;
    next: ProjectLink | null;
}

// The CV request form (src/http/handlers/cv.rs).
export interface CvPage {
    profile: Contact;
    available: boolean;
    site_key: string | null;
    purposes: { value: string; label: string }[];
}

// What the form flashes once the request is accepted.
export interface CvDownload {
    name: string;
    url: string;
}

// A row on the admin CV page (src/http/handlers/admin/cv.rs).
export interface CvRequestRow {
    id: number;
    name: string;
    email: string;
    organization: string | null;
    purpose: string;
    message: string | null;
    downloaded_at: string | null;
    created_at: string;
}
