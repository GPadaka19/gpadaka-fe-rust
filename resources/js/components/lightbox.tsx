import { useCallback, useEffect, useRef } from 'react';
import type { Dispatch, MouseEvent, PointerEvent, SetStateAction } from 'react';

import { ChevronLeftIcon, ChevronRightIcon, CloseIcon } from './site';

export interface Slide {
    src: string;
    alt: string;
}

/** With a modifier key, a link to an image opens it in a new tab or window as usual, not in the lightbox. */
export function opensInLightbox(event: MouseEvent) {
    return !(event.metaKey || event.ctrlKey || event.shiftKey || event.altKey);
}

/**
 * Shows images full size over the page, one at a time. Escape closes it (a modal <dialog> does that itself);
 * the arrow keys, the buttons, a two-finger swipe on a trackpad and a swipe on a touch screen move between them.
 */
export function Lightbox({
    slides,
    index,
    onIndexChange,
    label,
}: {
    slides: Slide[];
    index: number | null;
    onIndexChange: Dispatch<SetStateAction<number | null>>;
    label: string;
}) {
    const dialog = useRef<HTMLDialogElement>(null);
    const touchStart = useRef<{ x: number; y: number } | null>(null);
    const swipedByTouch = useRef(false);
    const open = index !== null;
    const count = slides.length;
    const slide = index === null ? null : slides[index];

    const step = useCallback(
        (by: 1 | -1) => onIndexChange((current) => (current === null ? null : (current + by + count) % count)),
        [count, onIndexChange],
    );
    const close = () => onIndexChange(null);

    useEffect(() => {
        const element = dialog.current;
        if (open && !element?.open) {
            element?.showModal();
        } else if (!open && element?.open) {
            element.close();
        }
    }, [open]);

    useEffect(() => {
        const element = dialog.current;
        if (!open || !element) {
            return;
        }

        function onKeyDown(event: KeyboardEvent) {
            if (event.key === 'ArrowRight' || event.key === 'ArrowLeft') {
                event.preventDefault();
                step(event.key === 'ArrowRight' ? 1 : -1);
            }
        }

        // A trackpad swipe arrives as a stream of wheel events, momentum included, so one stream makes one step.
        let travelled = 0;
        let stepped = false;
        let settle: number | undefined;
        function onWheel(event: WheelEvent) {
            if (event.ctrlKey) {
                return; // a pinch, left to zoom
            }
            // Keeps the page behind still, and stops the browser taking a sideways swipe for Back.
            event.preventDefault();
            window.clearTimeout(settle);
            settle = window.setTimeout(() => {
                travelled = 0;
                stepped = false;
            }, 200);
            if (stepped || Math.abs(event.deltaX) <= Math.abs(event.deltaY)) {
                return;
            }
            travelled += event.deltaX;
            if (Math.abs(travelled) >= 40) {
                stepped = true;
                step(travelled > 0 ? 1 : -1);
            }
        }

        window.addEventListener('keydown', onKeyDown);
        element.addEventListener('wheel', onWheel, { passive: false });
        return () => {
            window.removeEventListener('keydown', onKeyDown);
            element.removeEventListener('wheel', onWheel);
            window.clearTimeout(settle);
        };
    }, [open, step]);

    // Fetch the neighbours too, so the next swipe shows an image rather than a blank.
    useEffect(() => {
        if (index === null || count < 2) {
            return;
        }
        for (const neighbour of [slides[(index + 1) % count], slides[(index - 1 + count) % count]]) {
            new Image().src = neighbour.src;
        }
    }, [index, count, slides]);

    function onPointerDown(event: PointerEvent) {
        swipedByTouch.current = false;
        touchStart.current = event.pointerType === 'mouse' ? null : { x: event.clientX, y: event.clientY };
    }

    function onPointerUp(event: PointerEvent) {
        const start = touchStart.current;
        touchStart.current = null;
        if (!start) {
            return;
        }
        const across = event.clientX - start.x;
        if (Math.abs(across) >= 50 && Math.abs(across) > Math.abs(event.clientY - start.y)) {
            swipedByTouch.current = true;
            step(across < 0 ? 1 : -1);
        }
    }

    // A click beside the image closes the lightbox, but not the click a touch screen may send after a swipe.
    function onClick(event: MouseEvent) {
        if (swipedByTouch.current) {
            swipedByTouch.current = false;
        } else if (event.target instanceof Element && !event.target.closest('img, button')) {
            close();
        }
    }

    const buttonClass =
        'flex size-11 items-center justify-center text-white hover:bg-white/15 focus-visible:outline-white';

    return (
        <dialog
            ref={dialog}
            aria-label={label}
            onClose={close}
            onClick={onClick}
            onPointerDown={onPointerDown}
            onPointerUp={onPointerUp}
            onPointerCancel={() => {
                touchStart.current = null;
            }}
            className="lightbox size-full max-h-none max-w-none touch-pinch-zoom bg-night/95 text-white"
        >
            {slide && index !== null && (
                <div className="flex size-full flex-col">
                    <div className="flex items-center justify-between py-2 pr-2 pl-5 sm:pr-4 sm:pl-8">
                        <p className="font-mono text-[13px] text-[#999]" aria-live="polite">
                            {index + 1} / {count}
                        </p>
                        <button type="button" onClick={close} aria-label="Close" className={buttonClass}>
                            <CloseIcon />
                        </button>
                    </div>
                    <div className="relative flex min-h-0 flex-1 items-center justify-center px-4 pb-6 sm:px-20">
                        <img src={slide.src} alt={slide.alt} className="max-h-full max-w-full object-contain" />
                        {count > 1 && (
                            <>
                                <button
                                    type="button"
                                    onClick={() => step(-1)}
                                    aria-label="Previous image"
                                    className={`absolute top-1/2 left-2 -translate-y-1/2 bg-black/40 sm:left-4 ${buttonClass}`}
                                >
                                    <ChevronLeftIcon />
                                </button>
                                <button
                                    type="button"
                                    onClick={() => step(1)}
                                    aria-label="Next image"
                                    className={`absolute top-1/2 right-2 -translate-y-1/2 bg-black/40 sm:right-4 ${buttonClass}`}
                                >
                                    <ChevronRightIcon />
                                </button>
                            </>
                        )}
                    </div>
                </div>
            )}
        </dialog>
    );
}
