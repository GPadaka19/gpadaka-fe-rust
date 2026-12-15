import '../css/app.css';
import { createInertiaApp, router } from '@inertiajs/react';

import { startAnalytics } from './analytics';

// Listen before the app starts, so the first page's navigate event loads the tag.
if (typeof window !== 'undefined') {
    startAnalytics();
}

void createInertiaApp({
    serverHead: true,
    progress: {
        color: '#1a4be0',
    },
});

if (import.meta.env.DEV && typeof document !== 'undefined') {
    document.addEventListener('laravel:restarted', (event) => {
        event.preventDefault();
        router.reload();
    });
}
