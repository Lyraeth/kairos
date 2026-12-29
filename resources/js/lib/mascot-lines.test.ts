import { expect, test } from 'vite-plus/test';

import { linesFor, repliesFor } from '@/lib/mascot-lines';
import { app, assistant, coding, music, presence } from '@/lib/sample-presence';
import { texts } from '@/lib/text';

const text = texts.en;
const { mascotSeasonLines } = text;
const mascotLines = text.mascotLines('Claude');

test('an idle mascot just chats', () => {
    expect(linesFor(text, presence(), null, null)).toEqual(mascotLines.idle);
});

test('topics take turns', () => {
    const lines = linesFor(text, presence({ coding, assistants: [assistant('waiting')] }), null, null);

    expect(lines).toEqual([
        mascotLines.waiting[0],
        mascotLines.coding[0],
        mascotLines.waiting[1],
        mascotLines.coding[1],
        mascotLines.waiting[2],
        mascotLines.coding[2],
    ]);
});

test('the mascot names the AI at work', () => {
    const lines = linesFor(text, presence({ assistants: [assistant('working', 'codex')] }), null, null);

    expect(lines).toContain('Codex types, I supervise');
    expect(lines.join()).not.toContain('Claude');
});

test('the mascot never asks for an answer after a session stops', () => {
    const current = presence({ assistants: [assistant('idle')] });
    expect(linesFor(text, current, null, null)).toEqual(mascotLines.idle);
});

test('music sounds different while coding', () => {
    expect(linesFor(text, presence({ music }), null, null)).toEqual(mascotLines.music);
    expect(linesFor(text, presence({ coding, music }), null, null)).toContain(mascotLines.codingToMusic[0]);
});

test('the focused app is only mentioned while online', () => {
    expect(linesFor(text, presence({ app }), null, null)).toContain('Firefox again, huh');
    expect(linesFor(text, presence({ state: 'away', app }), null, null)).toEqual(mascotLines.away);
});

test('a crowd is only mentioned when the owner shares it and someone else is watching', () => {
    const [crowdLine] = mascotLines.crowd;

    expect(linesFor(text, presence(), null, 2)).toContain(crowdLine);
    expect(linesFor(text, presence(), null, 1)).not.toContain(crowdLine);
    expect(linesFor(text, presence(), null, null)).not.toContain(crowdLine);
});

test('a season opens the conversation', () => {
    const lines = linesFor(text, presence(), 'christmas', null);

    expect(lines[0]).toBe(mascotSeasonLines.christmas[0]);
    expect(lines).toEqual(expect.arrayContaining([...mascotSeasonLines.christmas, ...mascotLines.idle]));
});

test('a sleeping mascot only snores', () => {
    const asleep = presence({ state: 'offline', coding, app });

    expect(linesFor(text, asleep, 'christmas', 5)).toEqual(mascotLines.asleep);
    expect(repliesFor(text, 'duck', true)).toEqual(text.mascotSleepyReplies);
});

test('a clicked mascot answers with its own cry', () => {
    expect(repliesFor(text, 'duck', false)).toContain('quack!');
});
