import { expect, test } from 'vite-plus/test';

import { sorted } from '@/lib/members';
import { presence } from '@/lib/sample-presence';
import type { Presence } from '@/types/presence';

function member(name: string, state: Presence['state']) {
    return { id: name, presence: presence({ state, profile: { name, mascot: 'cat' } }) };
}

test('people who are around come first, then by name', () => {
    const members = [
        member('Ayu', 'offline'),
        member('Sari', 'online'),
        member('Dewi', 'away'),
        member('Budi', 'online'),
    ];

    expect(sorted(members).map(({ id }) => id)).toEqual(['Budi', 'Sari', 'Dewi', 'Ayu']);
});
