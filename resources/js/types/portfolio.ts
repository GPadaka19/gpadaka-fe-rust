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
    projects: Project[];
    achievements: { id: number; date: string; title: string }[];
}
