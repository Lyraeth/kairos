import { describe, expect, test } from 'vite-plus/test';

import { app, assistant, coding, music, presence } from '@/lib/sample-presence';
import { texts } from '@/lib/text';

const { en, id } = texts;

describe('headline', () => {
    test.each([
        [presence(), 'At the laptop.', 'Lagi di depan laptop.'],
        [presence({ music }), 'Listening to music.', 'Lagi dengerin musik.'],
        [presence({ app }), 'Using Firefox.', 'Lagi buka Firefox.'],
        [presence({ coding, app }), 'Coding.', 'Lagi ngoding.'],
        [
            presence({ coding, assistants: [assistant('working')], music }),
            'Coding with Claude while listening to music.',
            'Lagi ngoding bareng Claude sambil dengerin musik.',
        ],
        [
            presence({ coding, assistants: [assistant('working', 'codex')] }),
            'Coding with Codex.',
            'Lagi ngoding bareng Codex.',
        ],
        [
            presence({
                coding,
                assistants: [assistant('working'), assistant('working'), assistant('permission', 'codex')],
            }),
            'Coding with Claude and Codex.',
            'Lagi ngoding bareng Claude dan Codex.',
        ],
        [
            presence({ state: 'away', assistants: [assistant('working'), assistant('working', 'codex')] }),
            'Away for a bit, Claude and Codex are still working.',
            'Pergi sebentar, Claude dan Codex masih kerja.',
        ],
        [
            presence({ state: 'away', assistants: [assistant('working'), assistant('idle', 'codex')] }),
            'Away for a bit, Claude is still working.',
            'Pergi sebentar, Claude masih kerja.',
        ],
        [presence({ state: 'away', music }), 'Away for a bit.', 'Pergi sebentar.'],
        [presence({ state: 'away', assistants: [assistant('waiting')] }), 'Away for a bit.', 'Pergi sebentar.'],
        [
            presence({ state: 'away', assistants: [assistant('working')] }),
            'Away for a bit, Claude is still working.',
            'Pergi sebentar, Claude masih kerja.',
        ],
        [presence({ state: 'offline' }), 'Not at the laptop right now.', 'Lagi nggak di depan laptop.'],
    ])('describes the presence in both languages (%#)', (current, english, indonesian) => {
        expect(en.headline(current)).toBe(english);
        expect(id.headline(current)).toBe(indonesian);
    });

    test('never names a project', () => {
        const current = presence({ coding, assistants: [assistant('working')] });

        expect(en.headline(current) + id.headline(current)).not.toContain('kairos');
    });
});

test('durations switch to hours after 59 minutes', () => {
    expect([59, 60, 125].map(en.duration)).toEqual(['59m', '1h 0m', '2h 5m']);
    expect([59, 60, 125].map(id.duration)).toEqual(['59m', '1j 0m', '2j 5m']);
});

test('token counts are shortened the way each language writes them', () => {
    expect(en.tokensWritten(1_540_000)).toBe('1.5M written today');
    expect(id.tokensWritten(1_540_000).replace(/\s/g, ' ')).toBe('1,5 jt ditulis hari ini');
});

test('time online says so once the owner has left', () => {
    expect(en.today('2h 5m', true)).toBe('2h 5m today');
    expect(en.today('2h 5m', false)).toBe('online 2h 5m today');
});

test('a limit without time left resets soon', () => {
    expect(en.resets('2h 5m')).toBe('resets in 2h 5m');
    expect(en.resets(null)).toBe('resets soon');
});

test('errors tell server problems from bad requests', () => {
    expect(en.errorMessage(404)).toBe('Page not found.');
    expect(en.errorMessage(500)).toBe('Something broke on the server.');
    expect(en.errorMessage(422)).toBe("This request couldn't be processed.");
});

test.each(Object.entries(texts))('mascot lines fit on one row on a phone in %s', (_, text) => {
    const lines = [...Object.values(text.mascotLines), ...Object.values(text.mascotSeasonLines)].flat();

    expect(lines.filter((line) => line.length > 36)).toEqual([]);
});
