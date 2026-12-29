import { createElement } from 'react';
import { renderToStaticMarkup } from 'react-dom/server';
import { expect, test } from 'vite-plus/test';

import { AssistantRows, offline } from '@/components/presence';
import { assistant } from '@/lib/sample-presence';

const now = '2026-12-24T10:05:00Z';

test.each([false, true])('each session has its own status, color, project and duration (compact %s)', (compact) => {
    const assistants = [
        { ...assistant('working'), project: 'kairos' },
        { ...assistant('permission', 'codex'), project: 'docs', since: '2026-12-24T10:04:00Z' },
        assistant('idle'),
    ];
    const html = renderToStaticMarkup(createElement(AssistantRows, { assistants, now, compact }));
    const rows = html.split('<dl ').slice(1);

    expect(rows).toHaveLength(3);
    expect(rows[0]).toMatch(/bg-blue-.*Claude.*lagi kerja.*kairos.*5m/);
    expect(rows[1]).toMatch(/bg-amber-.*Codex.*minta izin.*docs.*1m/);
    expect(rows[2]).toMatch(/bg-neutral-.*Claude.*lagi jeda.*5m/);
    expect(html.includes('project privat')).toBe(!compact);
});

test('offline has no assistant rows', () => {
    const html = renderToStaticMarkup(createElement(AssistantRows, { assistants: offline.assistants, now }));
    expect(html).not.toContain('<dl');
});
