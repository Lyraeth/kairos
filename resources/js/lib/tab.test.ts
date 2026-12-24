import { afterEach, expect, test, vi } from 'vite-plus/test';

import { tabNumber } from '@/lib/tab';

function stubStorage() {
    const items = new Map<string, string>();

    vi.stubGlobal('sessionStorage', {
        getItem: (key: string) => items.get(key) ?? null,
        setItem: (key: string, value: string) => items.set(key, value),
    });
}

afterEach(() => vi.unstubAllGlobals());

test('a tab keeps its number, and another tab gets its own', () => {
    stubStorage();
    const first = tabNumber();

    expect(first).toMatch(/^\d+$/);
    expect(tabNumber()).toBe(first);

    stubStorage();
    expect(tabNumber()).not.toBe(first);
});

test('a tab still gets a number while storage is blocked', () => {
    vi.stubGlobal('sessionStorage', {
        getItem: () => {
            throw new Error('blocked');
        },
    });

    expect(tabNumber()).toMatch(/^\d+$/);
    expect(tabNumber()).toBe(tabNumber());
});
