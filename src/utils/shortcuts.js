// Keyboard shortcut table (no Tauri/React imports) — unit-tested in shortcuts.test.js.

/** Shortcuts as shown in the settings panel. */
export const SHORTCUTS = [
    { id: 'theme', keys: 'Ctrl+D', label: '다크/라이트 전환' },
    { id: 'pin', keys: 'Ctrl+P', label: '항상 위' },
    { id: 'widget', keys: 'Ctrl+M', label: '미니 위젯' },
    { id: 'toggleAll', keys: 'Ctrl+E', label: '모두 접기·펼치기' },
    { id: 'section', keys: 'Ctrl+1~5', label: '카드 접기·펼치기' },
    { id: 'settings', keys: 'F1', label: '설정·도움말' },
    { id: 'close', keys: 'Esc', label: '설정 닫기' },
];

const CTRL_CODES = {
    KeyD: 'theme',
    KeyP: 'pin',
    KeyM: 'widget',
    KeyE: 'toggleAll',
};

const PLAIN_CODES = {
    F1: 'settings',
    Escape: 'close',
};

/**
 * Shortcut id for a keydown event ('theme', 'section-1', …) or null.
 * Uses the physical key (`code`): with a Korean IME active `key` is not the Latin letter.
 */
export function matchShortcut(event) {
    if (event.altKey || event.shiftKey || event.metaKey) return null;
    if (!event.ctrlKey) return PLAIN_CODES[event.code] ?? null;
    const digit = /^(?:Digit|Numpad)([1-5])$/.exec(event.code ?? '');
    if (digit) return `section-${digit[1]}`;
    return CTRL_CODES[event.code] ?? null;
}
