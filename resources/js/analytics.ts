import { router } from '@inertiajs/react';

declare global {
    interface Window {
        dataLayer?: unknown[];
        gtag?: (...args: unknown[]) => void;
    }
}

/** The GA4 events the site sends, with their parameters. */
interface Events {
    contact: { method: 'email' | 'github' | 'linkedin' };
    select_content: { content_type: 'project'; content_id: string };
    generate_lead: { lead_source: 'cv_request' };
}

export function track<Name extends keyof Events>(name: Name, params: Events[Name]) {
    window.gtag?.('event', name, params);
}

/**
 * Loads GA4 when the server shares a measurement ID. Inertia changes the URL before the next page's title is in
 * place, so the data stream's history-based page views would carry the previous title: they stay off in GA4, and
 * page views after the first are sent from here with the title from the page's server head.
 */
export function startAnalytics() {
    router.on('navigate', ({ detail: { page, type } }) => {
        const id = page.props.google_analytics_id;
        if (typeof id !== 'string') {
            return;
        }

        if (type === 'initial') {
            load(id);
        } else {
            window.gtag?.('event', 'page_view', {
                page_location: window.location.href,
                page_title: titleOf(page.props.head),
            });
        }
    });
}

function load(id: string) {
    const dataLayer = (window.dataLayer ??= []);
    window.gtag = function () {
        // gtag.js reads each call's arguments object; an array of them is ignored.
        // oxlint-disable-next-line prefer-rest-params
        dataLayer.push(arguments);
    };
    window.gtag('js', new Date());
    window.gtag('config', id);

    const script = document.createElement('script');
    script.async = true;
    script.src = `https://www.googletagmanager.com/gtag/js?id=${encodeURIComponent(id)}`;
    document.head.append(script);
}

/** The `<title>` among the head tags the server sends with each page. */
function titleOf(head: unknown): string {
    const tag = Array.isArray(head)
        ? head.find((element): element is string => typeof element === 'string' && element.startsWith('<title'))
        : undefined;

    return tag ? new DOMParser().parseFromString(tag, 'text/html').title : document.title;
}
