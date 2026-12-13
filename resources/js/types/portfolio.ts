// The shapes the Rust handlers send: models serialize with their column names.

export interface SharedProps {
    name: string;
    user: { name: string; email: string } | null;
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
    position: number;
}

export interface Achievement {
    id: number;
    title: string;
    achieved_on: string;
}

// The home page gets display-ready versions of some of them (src/http/handlers/home.rs).
export interface Portfolio {
    profile: Omit<Profile, 'id' | 'about'> & { about: string[] };
    focus: FocusArea[];
    experiences: { id: number; period: string; role: string; organization: string; summary: string; tags: string[] }[];
    projects: Omit<Project, 'description' | 'position'>[];
    achievements: { id: number; date: string; title: string }[];
}

// The project page (src/http/handlers/project.rs).
export interface Contact {
    name: string;
    email: string;
    github_url: string;
    linkedin_url: string;
    resume_url: string | null;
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
