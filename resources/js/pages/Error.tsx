interface Props {
    error: {
        status: number;
        message: string;
    };
}

export default function Error({ error }: Props) {
    return (
        <main className="flex min-h-screen flex-col items-start justify-center gap-6 px-6 sm:px-16">
            <p className="font-mono text-[13px] tracking-[0.08em] text-subtle uppercase">
                <span className="text-accent">{error.status}</span> / Error
            </p>
            <h1 className="max-w-2xl text-5xl leading-none font-bold tracking-[-0.035em]">{error.message}</h1>
            <a
                href="/"
                className="bg-accent-soft px-[18px] py-3 font-medium text-accent hover:bg-accent hover:text-white"
            >
                Back to home
            </a>
        </main>
    );
}
