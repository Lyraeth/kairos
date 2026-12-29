export type MascotKind = 'cat' | 'fox' | 'duck' | 'owl' | 'chicken' | 'cow' | 'goat' | 'deer' | 'monkey' | 'capybara';

/** Dresses the mascot up for a few days. */
export type Season = 'christmas' | 'newyear';

/** The AI coding tools that can report what they are doing. */
export type Tool = 'claude' | 'codex';

export interface Assistant {
    tool: Tool;
    activity: 'working' | 'permission' | 'idle' | 'waiting';
    project: string | null;
    since: string;
}

export interface LimitWindow {
    used_percentage: number;
    resets_at: string;
}

export interface Limits {
    five_hour: LimitWindow | null;
    seven_day: LimitWindow | null;
    /** How many points the 5-hour window rose since the last prompt. */
    gained_since_prompt: number | null;
}

export interface Presence {
    profile: { name: string; mascot: MascotKind; hats?: boolean };
    state: 'online' | 'away' | 'offline';
    online_minutes_today: number | null;
    note: string | null;
    coding: {
        project: string | null;
        is_private: boolean;
        editor: string | null;
        language: string | null;
        since: string;
    } | null;
    assistants: Assistant[];
    limits: Limits | null;
    codex_limits: Limits | null;
    tokens_today: { written: number; processed: number } | null;
    music: { title: string; artist: string | null; started_at: string | null; length_seconds: number | null } | null;
    app: { name: string; since: string } | null;
}

/** Someone in a room. */
export interface Member {
    id: string;
    presence: Presence;
}
