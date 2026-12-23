export interface Presence {
    state: 'online' | 'away' | 'offline';
    note: string | null;
    coding: { project: string | null; since: string } | null;
    claude: { activity: 'working' | 'waiting'; project: string | null; since: string } | null;
    music: { title: string; artist: string | null } | null;
    app: { name: string; since: string } | null;
}
