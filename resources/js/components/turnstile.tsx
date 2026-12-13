import { useEffect, useRef, useState } from 'react';

interface TurnstileApi {
    render(container: HTMLElement, options: Record<string, unknown>): string;
    reset(widgetId: string): void;
    remove(widgetId: string): void;
}

declare global {
    interface Window {
        turnstile?: TurnstileApi;
    }
}

const SCRIPT_URL = 'https://challenges.cloudflare.com/turnstile/v0/api.js?render=explicit';
let loading: Promise<TurnstileApi> | null = null;

function loadTurnstile(): Promise<TurnstileApi> {
    if (window.turnstile) {
        return Promise.resolve(window.turnstile);
    }

    loading ??= new Promise((resolve, reject) => {
        const script = document.createElement('script');
        script.src = SCRIPT_URL;
        script.async = true;
        script.onload = () =>
            window.turnstile ? resolve(window.turnstile) : reject(new Error('Turnstile is missing'));
        script.onerror = () => {
            loading = null;
            reject(new Error('Turnstile could not load'));
        };
        document.head.appendChild(script);
    });

    return loading;
}

/**
 * Cloudflare's bot check. Calls `onToken` with the token to send along with the form, or with an empty
 * string when the token expires. Tokens work once, so bump `resetKey` after every submission that fails.
 */
export function Turnstile({
    siteKey,
    onToken,
    resetKey,
}: {
    siteKey: string;
    onToken: (token: string) => void;
    resetKey: number;
}) {
    const container = useRef<HTMLDivElement>(null);
    const widget = useRef<string | null>(null);
    const latestOnToken = useRef(onToken);
    const [failed, setFailed] = useState(false);

    useEffect(() => {
        latestOnToken.current = onToken;
    }, [onToken]);

    useEffect(() => {
        let cancelled = false;

        loadTurnstile()
            .then((turnstile) => {
                if (cancelled || !container.current) {
                    return;
                }
                widget.current = turnstile.render(container.current, {
                    sitekey: siteKey,
                    theme: 'light',
                    size: 'flexible',
                    callback: (token: string) => latestOnToken.current(token),
                    'expired-callback': () => latestOnToken.current(''),
                    'error-callback': () => latestOnToken.current(''),
                });
            })
            .catch(() => setFailed(true));

        return () => {
            cancelled = true;
            if (widget.current && window.turnstile) {
                window.turnstile.remove(widget.current);
            }
            widget.current = null;
        };
    }, [siteKey]);

    useEffect(() => {
        if (resetKey > 0 && widget.current && window.turnstile) {
            window.turnstile.reset(widget.current);
            latestOnToken.current('');
        }
    }, [resetKey]);

    if (failed) {
        return (
            <p className="bg-surface px-4 py-3 text-[15px] text-muted">
                The bot check couldn&apos;t load. If a content blocker is on, allow challenges.cloudflare.com on this
                page, then reload.
            </p>
        );
    }

    return <div ref={container} className="min-h-[65px]" />;
}
