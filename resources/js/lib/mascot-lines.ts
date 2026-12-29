import { type Text, type Topic, toolNames } from '@/lib/text';
import type { MascotKind, Presence, Season } from '@/types/presence';

/** Takes turns between everything going on, so no topic is repeated while another one waits. */
export function linesFor(text: Text, presence: Presence, season: Season | null, viewers: number | null) {
    const topics = topicsFor(presence);
    if (presence.state !== 'offline' && viewers !== null && viewers > 1) topics.push('crowd');

    const { state, assistants, app } = presence;
    const mascotLines = text.mascotLines(toolNames[assistants[0]?.tool ?? 'claude']);
    const appLines = state === 'online' && app ? [text.mascotAppLine(app.name)] : [];

    const seasonLines = state !== 'offline' && season ? text.mascotSeasonLines[season] : [];

    return [
        ...seasonLines.slice(0, 1),
        ...([0, 1, 2] as const).flatMap((round) => topics.map((topic) => mascotLines[topic][round])),
        ...appLines,
        ...seasonLines.slice(1),
    ];
}

function topicsFor({ state, coding, assistants, music }: Presence): Topic[] {
    if (state === 'offline') return ['asleep'];
    if (state === 'away') return ['away'];

    const topics: Topic[] = [];
    const activity = assistants[0]?.activity;
    if (activity === 'working') topics.push('supervising');
    if (activity === 'waiting' || activity === 'permission') topics.push('waiting');
    if (coding) topics.push('coding');
    if (music) topics.push(coding ? 'codingToMusic' : 'music');

    return topics.length > 0 ? topics : ['idle'];
}

export function repliesFor(text: Text, mascot: MascotKind, isAsleep: boolean) {
    return isAsleep ? text.mascotSleepyReplies : text.mascotReplies(text.mascotCries[mascot]);
}
