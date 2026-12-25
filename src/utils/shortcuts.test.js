import { test } from 'node:test';
import assert from 'node:assert/strict';
import { SHORTCUTS, matchShortcut } from './shortcuts.js';

const ctrl = (code, extra = {}) => ({ code, ctrlKey: true, ...extra });

test('matchShortcut: Ctrl combinations', () => {
    assert.equal(matchShortcut(ctrl('KeyD')), 'theme');
    assert.equal(matchShortcut(ctrl('KeyP')), 'pin');
    assert.equal(matchShortcut(ctrl('KeyM')), 'widget');
    assert.equal(matchShortcut(ctrl('KeyE')), 'toggleAll');
});

test('matchShortcut: section digits', () => {
    assert.equal(matchShortcut(ctrl('Digit1')), 'section-1');
    assert.equal(matchShortcut(ctrl('Numpad5')), 'section-5');
    assert.equal(matchShortcut(ctrl('Digit6')), null);
    assert.equal(matchShortcut(ctrl('Digit0')), null);
});

test('matchShortcut: plain keys', () => {
    assert.equal(matchShortcut({ code: 'F1' }), 'settings');
    assert.equal(matchShortcut({ code: 'Escape' }), 'close');
    assert.equal(matchShortcut({ code: 'KeyD' }), null);
    assert.equal(matchShortcut(ctrl('F1')), null);
});

test('matchShortcut: physical key wins over the IME-dependent key value', () => {
    assert.equal(matchShortcut(ctrl('KeyD', { key: 'ㅇ' })), 'theme');
    assert.equal(matchShortcut(ctrl('KeyE', { key: 'Process' })), 'toggleAll');
});

test('matchShortcut: rejects extra modifiers and unknown keys', () => {
    assert.equal(matchShortcut(ctrl('KeyD', { altKey: true })), null);
    assert.equal(matchShortcut(ctrl('KeyP', { shiftKey: true })), null);
    assert.equal(matchShortcut({ code: 'F1', metaKey: true }), null);
    assert.equal(matchShortcut(ctrl(undefined)), null);
});

test('SHORTCUTS entries are complete and unique', () => {
    assert.equal(new Set(SHORTCUTS.map((s) => s.id)).size, SHORTCUTS.length);
    for (const s of SHORTCUTS) assert.ok(s.keys && s.label);
});
