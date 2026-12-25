import { useEffect, useRef } from 'react';
import { matchShortcut } from '../utils/shortcuts';

/**
 * Handle keyboard shortcuts while the component is mounted: `{ theme: fn, 'section-1': fn }`.
 * Ids without a handler are left to other listeners and the browser default.
 */
export function useShortcuts(handlers) {
    const latest = useRef(handlers);

    useEffect(() => {
        latest.current = handlers;
    });

    useEffect(() => {
        const onKeyDown = (event) => {
            const handler = latest.current[matchShortcut(event)];
            if (!handler) return;
            // Also for auto-repeat, otherwise holding Ctrl+P would open the WebView print dialog.
            event.preventDefault();
            if (!event.repeat) handler();
        };
        window.addEventListener('keydown', onKeyDown);
        return () => window.removeEventListener('keydown', onKeyDown);
    }, []);
}
