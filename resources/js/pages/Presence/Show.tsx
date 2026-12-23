import { Head, Link, router, usePage, usePoll } from '@inertiajs/react';
import { type ReactNode, useEffect, useRef, useState } from 'react';

import { LanguageIcon, languageName } from '@/components/language-icon';
import type { Pose } from '@/components/mascot';
import { Fade, Reveal } from '@/components/motion';
import { TalkingMascot } from '@/components/talking-mascot';
import { Badge } from '@/components/ui/badge';
import { Card } from '@/components/ui/card';
import type { LimitWindow, MascotKind, Presence } from '@/types/presence';

interface Snapshot {
    presence: Presence;
    now: string;
}

interface Props extends Snapshot {
    preview?: boolean;
}

type Connection = 'connecting' | 'live' | 'polling' | 'lost';

const offline: Omit<Presence, 'profile'> = {
    state: 'offline',
    online_minutes_today: null,
    note: null,
    coding: null,
    claude: null,
    limits: null,
    music: null,
    app: null,
};

const stateLabels = { online: 'Online', away: 'Away', offline: 'Offline' };

const connectionLabels: Record<Connection, string> = {
    connecting: 'Menyambung',
    live: 'Live',
    polling: 'Diperbarui tiap 10 detik',
    lost: 'Koneksi terputus, mencoba lagi',
};

const refreshMilliseconds = 10_000;

// The server sends something at least every 10 seconds, so a longer silence means the connection is dead.
const silenceMilliseconds = 25_000;

const scenarios = ['online', 'coding', 'claude', 'private', 'music', 'away', 'offline'];

const mascots: MascotKind[] = ['cat', 'fox', 'duck'];

export default function Show({ preview = false, ...initial }: Props) {
    const { presence, now, connection } = usePresence(initial, !preview);
    const current = connection === 'lost' ? { ...offline, profile: presence.profile } : presence;
    const { profile, state, online_minutes_today, note, coding, claude, limits, music, app } = current;
    const headline = note ?? headlineFor(current);

    return (
        <>
            <Head title={`${profile.name} · ${stateLabels[state]}`} />

            <div className="flex min-h-dvh flex-col px-4 sm:px-8">
                <main className="mx-auto flex w-full max-w-2xl grow flex-col justify-center border-x">
                    <Card className="relative gap-0 rounded-none border-x-0 py-0 shadow-none">
                        <Corners />

                        <header className="grid grid-cols-[auto_1fr] items-center gap-x-5 gap-y-4 p-5 sm:gap-x-8 sm:p-8">
                            <TalkingMascot presence={current} pose={poseFor(current)} />

                            <div className="flex min-w-0 flex-col items-start gap-2">
                                <div className="flex flex-wrap items-center gap-x-3 gap-y-1">
                                    <Badge
                                        variant="outline"
                                        className={`rounded-none ${state === 'offline' ? 'text-muted-foreground' : ''}`}
                                    >
                                        <StateDot state={state} />
                                        <Fade id={state}>{stateLabels[state]}</Fade>
                                    </Badge>
                                    {online_minutes_today !== null && online_minutes_today > 0 && (
                                        <span className="text-xs text-muted-foreground tabular-nums">
                                            {state !== 'online' && 'online '}
                                            {duration(online_minutes_today)} hari ini
                                        </span>
                                    )}
                                </div>
                                <h1 className="font-pixel text-4xl leading-none wrap-anywhere sm:text-5xl">
                                    {profile.name}
                                </h1>
                                <p className="text-sm text-pretty wrap-anywhere text-muted-foreground">
                                    <Fade id={headline}>{headline}</Fade>
                                </p>
                            </div>
                        </header>

                        <Reveal value={coding}>
                            {(coding) => (
                                <Row
                                    label="Ngoding"
                                    id={[coding.project, coding.editor, coding.language].join()}
                                    duration={elapsed(coding.since, now)}
                                >
                                    <CodingDetails coding={coding} />
                                </Row>
                            )}
                        </Reveal>
                        <Reveal value={claude}>
                            {(claude) => (
                                <Row
                                    label="Claude"
                                    id={[claude.activity, claude.project].join()}
                                    duration={elapsed(claude.since, now)}
                                >
                                    {claude.activity === 'working' ? 'lagi kerja' : 'nunggu jawaban'}
                                    <Detail>{claude.project ?? 'project privat'}</Detail>
                                </Row>
                            )}
                        </Reveal>
                        <Reveal value={limits}>
                            {({ five_hour, seven_day }) => (
                                <Row label="Limit Claude" id="limits">
                                    <span className="grid gap-3">
                                        {five_hour && <Limit label="5 jam" window={five_hour} now={now} />}
                                        {seven_day && <Limit label="Mingguan" window={seven_day} now={now} />}
                                    </span>
                                </Row>
                            )}
                        </Reveal>
                        <Reveal value={music}>{(music) => <MusicRow music={music} now={now} />}</Reveal>
                        <Reveal value={app}>
                            {(app) => (
                                <Row label="Aplikasi" id={app.name} duration={elapsed(app.since, now)}>
                                    {app.name}
                                </Row>
                            )}
                        </Reveal>
                    </Card>

                    <ConnectionIndicator connection={preview ? 'live' : connection} />
                </main>

                {preview && <PreviewNav mascot={profile.mascot} />}
            </div>
        </>
    );
}

interface RowProps {
    label: string;
    /** Changes whenever the content does, but not with the duration. */
    id: string;
    duration?: string;
    children: ReactNode;
}

function Row({ label, id, duration, children }: RowProps) {
    return (
        <dl className="grid grid-cols-[5.5rem_1fr_auto] gap-3 border-t px-5 py-4 text-sm sm:grid-cols-[8rem_1fr_auto] sm:px-8">
            <dt className="text-muted-foreground">{label}</dt>
            <dd className={`min-w-0 wrap-anywhere ${duration ? '' : 'col-span-2'}`}>
                <Fade id={id}>{children}</Fade>
            </dd>
            {duration && <dd className="text-muted-foreground tabular-nums">{duration}</dd>}
        </dl>
    );
}

function MusicRow({ music, now }: { music: NonNullable<Presence['music']>; now: string }) {
    const { title, artist, started_at, length_seconds } = music;
    const position = useSecondsSince(started_at, now);
    const hasProgress = position !== null && length_seconds !== null;

    return (
        <Row
            label="Musik"
            id={[title, artist].join()}
            duration={position !== null && !hasProgress ? clock(position) : undefined}
        >
            {title}
            {artist && <Detail>{artist}</Detail>}
            {hasProgress && <SongProgress position={Math.min(position, length_seconds)} length={length_seconds} />}
        </Row>
    );
}

function SongProgress({ position, length }: { position: number; length: number }) {
    const played = position / Math.max(length, 1);
    const glide = 'ease-linear motion-safe:transition-transform motion-safe:duration-1000';

    return (
        <span className="mt-2 flex items-center gap-3 text-xs text-muted-foreground tabular-nums">
            <span aria-hidden="true" className="relative h-0.5 grow bg-border">
                <span
                    className={`block h-full origin-left bg-primary ${glide}`}
                    style={{ transform: `scaleX(${played})` }}
                />
                {/* As wide as the marker's path, so moving it by a percentage keeps the marker on the line. */}
                <span
                    className={`absolute -top-[3px] right-2 left-0 ${glide}`}
                    style={{ transform: `translateX(${played * 100}%)` }}
                >
                    <span className="block size-2 bg-primary" />
                </span>
            </span>
            {clock(position)} / {clock(length)}
        </span>
    );
}

function Limit({ label, window, now }: { label: string; window: LimitWindow; now: string }) {
    const { used_percentage, resets_at } = window;

    return (
        <span className="grid gap-1.5">
            <span className="flex flex-wrap justify-between gap-x-3">
                <span className="tabular-nums">
                    {label} {used_percentage}%
                </span>
                <span className="text-muted-foreground tabular-nums">reset {remaining(resets_at, now)}</span>
            </span>
            <span aria-hidden="true" className="h-0.5 bg-border">
                <span
                    className="block h-full origin-left bg-primary motion-safe:transition-transform motion-safe:duration-1000"
                    style={{ transform: `scaleX(${used_percentage / 100})` }}
                />
            </span>
        </span>
    );
}

function CodingDetails({ coding }: { coding: NonNullable<Presence['coding']> }) {
    const { is_private, editor, language } = coding;
    const project = coding.project ?? (is_private ? 'project privat' : null);
    const details = [languageName(language), project && editor].filter(Boolean).join(' · ');

    return (
        <span className="flex gap-2.5">
            <LanguageIcon id={language} className="mt-0.5 size-4 shrink-0" />
            <span className="min-w-0">
                {project ?? editor ?? 'project privat'}
                {details && <Detail>{details}</Detail>}
            </span>
        </span>
    );
}

function Detail({ children }: { children: ReactNode }) {
    return <span className="block text-muted-foreground">{children}</span>;
}

function StateDot({ state }: { state: Presence['state'] }) {
    const fill = { online: 'bg-primary', away: 'border border-primary', offline: 'border border-muted-foreground' };

    return <span className={`size-2 ${fill[state]}`} />;
}

function Corners() {
    return ['-top-1 -left-1', '-top-1 -right-1', '-bottom-1 -left-1', '-right-1 -bottom-1'].map((position) => (
        <span key={position} aria-hidden="true" className={`absolute size-[7px] border bg-background ${position}`} />
    ));
}

function ConnectionIndicator({ connection }: { connection: Connection }) {
    return (
        <div className="flex items-center gap-2 px-5 py-4 text-xs text-muted-foreground sm:px-8">
            <span
                aria-hidden="true"
                className={`size-1.5 ${connection === 'live' ? 'bg-primary motion-safe:animate-live' : 'bg-border'}`}
            />
            {connectionLabels[connection]}
        </div>
    );
}

function PreviewNav({ mascot }: { mascot: MascotKind }) {
    const { url } = usePage();

    return (
        <nav
            aria-label="Contoh kondisi"
            className="mx-auto flex w-full max-w-2xl flex-wrap gap-x-4 gap-y-2 border-x border-t p-5 text-xs text-muted-foreground sm:px-8"
        >
            {scenarios.map((scenario) => (
                <Link
                    key={scenario}
                    href={`/preview/${scenario}?mascot=${mascot}`}
                    preserveState
                    className="underline-offset-4 hover:text-foreground hover:underline"
                >
                    {scenario}
                </Link>
            ))}
            <span aria-hidden="true">|</span>
            {mascots.map((kind) => (
                <Link
                    key={kind}
                    href={`${url.split('?')[0]}?mascot=${kind}`}
                    preserveState
                    className="underline-offset-4 hover:text-foreground hover:underline"
                >
                    {kind}
                </Link>
            ))}
        </nav>
    );
}

/** Follows the live stream, and polls while the stream is unavailable. */
function usePresence(initial: Snapshot, enabled: boolean) {
    const [streamed, setStreamed] = useState<Snapshot | null>(null);
    const [connection, setConnection] = useState<Connection>('connecting');
    const [attempt, setAttempt] = useState(0);
    const isStreaming = connection === 'connecting' || connection === 'live';

    useEffect(() => {
        if (!enabled) return;

        const source = new EventSource('/presence/stream');
        let retry: ReturnType<typeof setTimeout>;

        const reconnectAfter = (milliseconds: number) => {
            clearTimeout(retry);
            retry = setTimeout(() => {
                setConnection((current) => (current === 'live' ? 'polling' : current));
                setAttempt((count) => count + 1);
            }, milliseconds);
        };

        source.addEventListener('update', (event: MessageEvent<string>) => {
            setStreamed(JSON.parse(event.data) as Snapshot);
            setConnection('live');
            reconnectAfter(silenceMilliseconds);
        });
        source.addEventListener('error', () => {
            setConnection((current) => (current === 'lost' ? current : 'polling'));
            reconnectAfter(refreshMilliseconds);
        });
        reconnectAfter(silenceMilliseconds);

        return () => {
            clearTimeout(retry);
            source.close();
        };
    }, [enabled, attempt]);

    const { start, stop } = usePoll(
        refreshMilliseconds,
        {
            only: ['presence', 'now'],
            onSuccess: () => setConnection((current) => (current === 'lost' ? 'polling' : current)),
        },
        { autoStart: false },
    );

    useEffect(() => {
        if (!enabled || isStreaming) return;

        start();
        return stop;
    }, [enabled, isStreaming, start, stop]);

    useEffect(() => {
        const markLost = () => {
            setConnection((current) => (current === 'live' ? current : 'lost'));
            return false;
        };
        const stopListening = [router.on('networkError', markLost), router.on('httpException', markLost)];

        return () => stopListening.forEach((stopEvent) => stopEvent());
    }, []);

    const isStreamNewer = streamed !== null && Date.parse(streamed.now) >= Date.parse(initial.now);

    return { ...(isStreamNewer ? streamed : initial), connection };
}

/** Counts on its own between updates, by the server's clock because the visitor's may be wrong. */
function useSecondsSince(since: string | null, now: string) {
    const [seconds, setSeconds] = useState(() => secondsBetween(since, Date.parse(now)));
    const serverOffset = useRef(-Infinity);

    useEffect(() => {
        // Updates arrive late by a varying amount, so the largest offset is the most accurate one.
        serverOffset.current = Math.max(serverOffset.current, Date.parse(now) - performance.now());

        const tick = () => setSeconds(secondsBetween(since, performance.now() + serverOffset.current));
        tick();
        const timer = setInterval(tick, 250);

        return () => clearInterval(timer);
    }, [since, now]);

    return seconds;
}

function secondsBetween(since: string | null, now: number) {
    return since === null ? null : Math.max(0, Math.floor((now - Date.parse(since)) / 1000));
}

function poseFor({ state, coding, music }: Presence): Pose {
    if (state === 'offline') return 'sleeping';
    if (state === 'away') return 'away';
    if (coding) return 'typing';
    return music ? 'music' : 'idle';
}

function headlineFor({ state, coding, claude, music, app }: Presence) {
    if (state === 'offline') return 'Lagi nggak di depan laptop.';
    if (state === 'away')
        return claude?.activity === 'working' ? 'Pergi sebentar, Claude masih kerja.' : 'Pergi sebentar.';

    const activity = coding ? `ngoding${claude ? ' bareng Claude' : ''}` : app && `buka ${app.name}`;

    if (activity) return `Lagi ${activity}${music ? ' sambil dengerin musik' : ''}.`;
    return music ? 'Lagi dengerin musik.' : 'Lagi di depan laptop.';
}

function elapsed(since: string, now: string) {
    const minutes = Math.max(0, Math.floor((Date.parse(now) - Date.parse(since)) / 60_000));

    return minutes > 0 ? duration(minutes) : 'baru aja';
}

function duration(minutes: number) {
    const hours = Math.floor(minutes / 60);

    return hours > 0 ? `${hours}j ${minutes % 60}m` : `${minutes}m`;
}

function remaining(until: string, now: string) {
    const minutes = Math.floor((Date.parse(until) - Date.parse(now)) / 60_000);
    const hours = Math.floor(minutes / 60);

    if (minutes < 1) return 'sebentar lagi';
    return hours >= 24 ? `${Math.floor(hours / 24)}h ${hours % 24}j lagi` : `${duration(minutes)} lagi`;
}

function clock(seconds: number) {
    const hours = Math.floor(seconds / 3600);
    const minutes = Math.floor(seconds / 60) % 60;
    const padded = (value: number) => String(value).padStart(2, '0');

    return `${hours > 0 ? `${hours}:${padded(minutes)}` : minutes}:${padded(seconds % 60)}`;
}
