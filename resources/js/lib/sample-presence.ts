import type { Assistant, Presence, Tool } from '@/types/presence';

const since = '2026-12-24T10:00:00Z';

export const coding: Presence['coding'] = { project: 'kairos', is_private: false, editor: null, language: null, since };
export const music: Presence['music'] = { title: 'Song', artist: null, started_at: null, length_seconds: null };
export const app: Presence['app'] = { name: 'Firefox', since };

export function assistant(activity: Assistant['activity'], tool: Tool = 'claude'): Assistant {
    return { tool, activity, project: null, since };
}

/** Someone online and doing nothing in particular, for tests. */
export function presence(changes: Partial<Presence> = {}): Presence {
    return {
        profile: { name: 'Budi', mascot: 'cat' },
        state: 'online',
        online_minutes_today: null,
        note: null,
        coding: null,
        assistants: [],
        limits: null,
        codex_limits: null,
        tokens_today: null,
        music: null,
        app: null,
        ...changes,
    };
}
