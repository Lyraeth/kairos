import { Head, Link, usePage } from '@inertiajs/react';
import { type ReactNode, useEffect, useRef, useState } from 'react';

import { LanguageProvider, useText } from '@/components/language';
import { mascots } from '@/components/mascot';
import { Fade, Reveal } from '@/components/motion';
import { CodingDetails, Corners, Detail, elapsed, Footer, offline, poseFor, StateDot } from '@/components/presence';
import { TalkingMascot } from '@/components/talking-mascot';
import { Badge } from '@/components/ui/badge';
import { Card } from '@/components/ui/card';
import { useLive } from '@/lib/live';
import { type Text, toolNames } from '@/lib/text';
import type { LimitWindow, MascotKind, Presence, Season } from '@/types/presence';

interface Snapshot {
    presence: Presence;
    now: string;
    season: Season | null;
    /** Only sent by the live stream, and only while the owner shares it. */
    viewers?: number | null;
}

interface Props extends Snapshot {
    preview?: boolean;
}

const refreshedProps = ['presence', 'now', 'season'];

const scenarios = ['online', 'coding', 'claude', 'codex', 'private', 'music', 'away', 'offline'];

export default function Show(props: Props) {
    return (
        <LanguageProvider>
            <PresencePage {...props} />
        </LanguageProvider>
    );
}

function PresencePage({ preview = false, ...initial }: Props) {
    const text = useText();
    const { presence, now, season, viewers, connection } = useLive(
        initial,
        preview ? null : '/presence/stream',
        refreshedProps,
    );
    const current = connection === 'lost' ? { ...offline, profile: presence.profile } : presence;
    const { profile, state, online_minutes_today, note, coding, claude, limits, tokens_today, music, app } = current;
    const shownConnection = preview ? 'live' : connection;
    const shownViewers = shownConnection === 'live' ? (viewers ?? null) : null;
    const headline = note ?? text.headline(current);

    return (
        <>
            <Head title={`${profile.name} · ${text.states[state]}`} />

            <div className="flex min-h-dvh flex-col px-4 sm:px-8">
                <main className="mx-auto flex w-full max-w-2xl grow flex-col border-x">
                    <Card className="relative my-auto gap-0 rounded-none border-x-0 py-0 shadow-none">
                        <Corners />

                        <header className="grid grid-cols-[auto_1fr] items-center gap-x-5 gap-y-4 p-5 sm:gap-x-8 sm:p-8">
                            <TalkingMascot
                                presence={current}
                                pose={poseFor(current)}
                                season={season}
                                viewers={shownViewers}
                            />

                            <div className="flex min-w-0 flex-col items-start gap-2">
                                <div className="flex flex-wrap items-center gap-x-3 gap-y-1">
                                    <Badge
                                        variant="outline"
                                        className={`rounded-none ${state === 'offline' ? 'text-muted-foreground' : ''}`}
                                    >
                                        <StateDot state={state} />
                                        <Fade id={state}>{text.states[state]}</Fade>
                                    </Badge>
                                    {online_minutes_today !== null && online_minutes_today > 0 && (
                                        <span className="text-xs text-muted-foreground tabular-nums">
                                            {text.today(text.duration(online_minutes_today), state === 'online')}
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
                                    label={text.rows.coding}
                                    id={[coding.project, coding.editor, coding.language].join()}
                                    duration={elapsed(text, coding.since, now)}
                                >
                                    <CodingDetails coding={coding} />
                                </Row>
                            )}
                        </Reveal>
                        <Reveal value={claude}>
                            {(claude) => (
                                <Row
                                    label={toolNames[claude.tool]}
                                    id={[claude.tool, claude.activity, claude.project].join()}
                                    duration={elapsed(text, claude.since, now)}
                                >
                                    {claude.activity === 'working' ? text.working : text.waiting}
                                    <Detail>{claude.project ?? text.privateProject}</Detail>
                                </Row>
                            )}
                        </Reveal>
                        <Reveal value={limits}>
                            {({ five_hour, seven_day, gained_since_prompt }) => (
                                <Row label={text.rows.limits} id="limits">
                                    <span className="grid gap-3">
                                        {five_hour && (
                                            <Limit
                                                label={text.fiveHours}
                                                window={five_hour}
                                                gained={gained_since_prompt}
                                                now={now}
                                            />
                                        )}
                                        {seven_day && <Limit label={text.weekly} window={seven_day} now={now} />}
                                    </span>
                                </Row>
                            )}
                        </Reveal>
                        <Reveal value={tokens_today?.processed ? tokens_today : null}>
                            {({ written, processed }) => (
                                <Row label={text.rows.tokens} id="tokens">
                                    <span className="tabular-nums">{text.tokensWritten(written)}</span>
                                    <Detail>{text.tokensProcessed(processed)}</Detail>
                                </Row>
                            )}
                        </Reveal>
                        <Reveal value={music}>{(music) => <MusicRow music={music} now={now} />}</Reveal>
                        <Reveal value={app}>
                            {(app) => (
                                <Row label={text.rows.app} id={app.name} duration={elapsed(text, app.since, now)}>
                                    {app.name}
                                </Row>
                            )}
                        </Reveal>
                    </Card>

                    <div className="relative -mt-px border-t">
                        <Corners edge="top" />
                        <Footer connection={shownConnection} viewers={shownViewers} />
                    </div>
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
    const text = useText();
    const position = useSecondsSince(started_at, now);
    const hasProgress = position !== null && length_seconds !== null;

    return (
        <Row
            label={text.rows.music}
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

function Limit({
    label,
    window,
    gained,
    now,
}: {
    label: string;
    window: LimitWindow;
    gained?: number | null;
    now: string;
}) {
    const text = useText();
    const { used_percentage, resets_at } = window;

    return (
        <span className="grid gap-1.5">
            <span className="flex flex-wrap justify-between gap-x-3">
                <span className="tabular-nums">
                    {label} {used_percentage}%
                    {gained ? <span className="text-muted-foreground"> · {text.gained(gained)}</span> : null}
                </span>
                <span className="text-muted-foreground tabular-nums">
                    {text.resets(remaining(text, resets_at, now))}
                </span>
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

function remaining(text: Text, until: string, now: string) {
    const minutes = Math.floor((Date.parse(until) - Date.parse(now)) / 60_000);
    const hours = Math.floor(minutes / 60);

    if (minutes < 1) return null;
    return hours >= 24 ? text.days(Math.floor(hours / 24), hours % 24) : text.duration(minutes);
}

function clock(seconds: number) {
    const hours = Math.floor(seconds / 3600);
    const minutes = Math.floor(seconds / 60) % 60;
    const padded = (value: number) => String(value).padStart(2, '0');

    return `${hours > 0 ? `${hours}:${padded(minutes)}` : minutes}:${padded(seconds % 60)}`;
}
