import { createElement } from 'react';
import { renderToStaticMarkup } from 'react-dom/server';
import { expect, test } from 'vite-plus/test';

import { LimitRows } from '@/components/limit-rows';
import type { Limits } from '@/types/presence';

const now = '2026-12-24T10:00:00Z';
const usage = (used_percentage: number, resets_at = '2026-12-24T12:15:00Z') => ({ used_percentage, resets_at });

function render(claude: Limits | null, codex: Limits | null) {
    return renderToStaticMarkup(createElement(LimitRows, { claude, codex, now }));
}

test('each tool has one row and percentages change color at 70 and 90', () => {
    const html = render(
        { five_hour: usage(69), seven_day: usage(70), gained_since_prompt: 3 },
        { five_hour: usage(89), seven_day: usage(90), gained_since_prompt: null },
    );
    const rows = html.split('<dl ').slice(1);
    expect(rows).toHaveLength(2);
    expect(rows[0]).toMatch(/Limit Claude.*69%.*\+3%.*reset 2j 15m lagi.*bg-green-.*70%.*bg-yellow-/);
    expect(rows[1]).toMatch(/Limit Codex.*89%.*bg-yellow-.*90%.*bg-red-/);
    expect(rows[1]).not.toContain('prompt');
});

test('only available windows that have not reset are visible', () => {
    const weekly = { five_hour: usage(92, now), seven_day: usage(0), gained_since_prompt: null };
    const html = render(null, weekly);
    expect(html).toContain('Limit Codex');
    expect(html).toContain('Mingguan 0%');
    expect(html).not.toContain('Claude');
    expect(html).not.toContain('5 jam');
    expect(render(null, { ...weekly, seven_day: null })).not.toContain('<dl');
    expect(render(null, null)).not.toContain('<dl');
});
