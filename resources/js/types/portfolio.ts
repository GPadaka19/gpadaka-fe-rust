// Mirrors the structs in src/content.rs that the home handler sends as props.

export interface Profile {
    name: string;
    role: string;
    tagline: string;
    location: string;
    email: string;
    github: string;
    linkedin: string;
    about: string[];
}

export interface Focus {
    title: string;
    description: string;
}

export interface Experience {
    period: string;
    role: string;
    organization: string;
    summary: string;
    tags: string[];
}

export interface Project {
    slug: string;
    name: string;
    summary: string;
    tags: string[];
    url: string | null;
    repo: string | null;
    image: string;
}

export interface Achievement {
    date: string;
    title: string;
}

export interface Portfolio {
    profile: Profile;
    focus: Focus[];
    experiences: Experience[];
    projects: Project[];
    achievements: Achievement[];
}
