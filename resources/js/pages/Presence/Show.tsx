import { Head, Link, router, usePoll } from '@inertiajs/react';
import { type ReactNode, useEffect, useState } from 'react';

import { LanguageIcon, languageName } from '@/components/language-icon';
import { Mascot, type Pose } from '@/components/mascot';
import { Badge } from '@/components/ui/badge';
import { Card } from '@/components/ui/card';
import type { Presence } from '@/types/presence';

interface Props {
    presence: Presence;
    now: string;
    preview?: boolean;
}

const offline: Presence = { state: 'offline', note: null, coding: null, claude: null, music: null, app: null };

const stateLabels = { online: 'Online', away: 'Away', offline: 'Offline' };

const refreshSeconds = 10;

const scenarios = ['online', 'coding', 'claude', 'private', 'music', 'away', 'offline'];

export default function Show({ presence, now, preview = false }: Props) {
    const { reachable, fetchedAt } = useRefresh();
    const current = reachable ? presence : offline;
    const { state, note, coding, claude, music, app } = current;
    const quiet = !coding && !claude && !music && !app;

    return (
        <>
            <Head title={`lyraeth · ${stateLabels[state]}`} />

            <div className="flex min-h-dvh flex-col px-4 sm:px-8">
                <main className="mx-auto flex w-full max-w-2xl grow flex-col justify-center border-x">
                    <Card className="relative gap-0 rounded-none border-x-0 py-0 shadow-none">
                        <Corners />

                        <header className="flex items-center gap-5 p-5 sm:gap-8 sm:p-8">
                            <Mascot pose={poseFor(current)} className="w-24 shrink-0 sm:w-36" />

                            <div className="flex min-w-0 flex-col items-start gap-2">
                                <Badge
                                    variant="outline"
                                    className={`rounded-none ${state === 'offline' ? 'text-muted-foreground' : ''}`}
                                >
                                    <StateDot state={state} />
                                    {stateLabels[state]}
                                </Badge>
                                <h1 className="font-pixel text-4xl leading-none sm:text-5xl">lyraeth</h1>
                                <p className="text-sm text-pretty wrap-anywhere text-muted-foreground">
                                    {note ?? headlineFor(current)}
                                </p>
                            </div>
                        </header>

                        {!quiet && (
                            <dl>
                                {coding && (
                                    <Row label="Ngoding" duration={elapsed(coding.since, now)}>
                                        <CodingDetails coding={coding} />
                                    </Row>
                                )}
                                {claude && (
                                    <Row label="Claude" duration={elapsed(claude.since, now)}>
                                        {claude.activity === 'working' ? 'lagi kerja' : 'nunggu jawaban'}
                                        <Detail>{claude.project ?? 'project privat'}</Detail>
                                    </Row>
                                )}
                                {music && (
                                    <Row label="Musik">
                                        {music.title}
                                        {music.artist && <Detail>{music.artist}</Detail>}
                                    </Row>
                                )}
                                {app && (
                                    <Row label="Aplikasi" duration={elapsed(app.since, now)}>
                                        {app.name}
                                    </Row>
                                )}
                            </dl>
                        )}
                    </Card>

                    <RefreshIndicator key={fetchedAt} reachable={reachable} />
                </main>

                {preview && <PreviewNav />}
            </div>
        </>
    );
}

function Row({ label, duration, children }: { label: string; duration?: string; children: ReactNode }) {
    return (
        <div className="grid grid-cols-[5.5rem_1fr_auto] gap-3 border-t px-5 py-4 text-sm sm:grid-cols-[8rem_1fr_auto] sm:px-8">
            <dt className="text-muted-foreground">{label}</dt>
            <dd className="min-w-0 wrap-anywhere">{children}</dd>
            {duration && <dd className="text-muted-foreground tabular-nums">{duration}</dd>}
        </div>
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

function RefreshIndicator({ reachable }: { reachable: boolean }) {
    const [seconds, setSeconds] = useState(0);

    useEffect(() => {
        const startedAt = Date.now();
        const timer = setInterval(() => setSeconds(Math.floor((Date.now() - startedAt) / 1000)), 1000);

        return () => clearInterval(timer);
    }, []);

    return (
        <div className="flex flex-wrap items-center gap-x-4 gap-y-2 px-5 py-4 text-xs text-muted-foreground tabular-nums sm:px-8">
            <span aria-hidden="true" className="flex gap-0.5">
                {Array.from({ length: refreshSeconds }, (_, index) => (
                    <span
                        key={index}
                        className={`size-1.5 ${reachable && index < seconds ? 'bg-primary' : 'bg-border'}`}
                    />
                ))}
            </span>
            {reachable ? `Diperbarui ${ago(seconds)}` : 'Koneksi terputus, mencoba lagi'}
        </div>
    );
}

function PreviewNav() {
    return (
        <nav
            aria-label="Contoh kondisi"
            className="mx-auto flex w-full max-w-2xl flex-wrap gap-x-4 gap-y-2 border-x border-t p-5 text-xs text-muted-foreground sm:px-8"
        >
            {scenarios.map((scenario) => (
                <Link
                    key={scenario}
                    href={`/preview/${scenario}`}
                    className="underline-offset-4 hover:text-foreground hover:underline"
                >
                    {scenario}
                </Link>
            ))}
        </nav>
    );
}

function useRefresh() {
    const [reachable, setReachable] = useState(true);
    const [fetchedAt, setFetchedAt] = useState(0);

    usePoll(refreshSeconds * 1000, {
        only: ['presence', 'now'],
        onSuccess: () => {
            setReachable(true);
            setFetchedAt(Date.now());
        },
    });

    useEffect(() => {
        const markUnreachable = () => {
            setReachable(false);
            return false;
        };
        const stopListening = [router.on('networkError', markUnreachable), router.on('httpException', markUnreachable)];

        return () => stopListening.forEach((stop) => stop());
    }, []);

    return { reachable, fetchedAt };
}

function poseFor({ state, coding, music }: Presence): Pose {
    if (state === 'offline') return 'sleeping';
    if (state === 'away') return 'away';
    if (coding) return 'typing';
    return music ? 'music' : 'idle';
}

function headlineFor({ state, coding, claude, music }: Presence) {
    if (state === 'offline') return 'Lagi nggak di depan laptop.';
    if (state === 'away')
        return claude?.activity === 'working' ? 'Pergi sebentar, Claude masih kerja.' : 'Pergi sebentar.';
    if (coding) return claude?.activity === 'working' ? 'Lagi ngoding bareng Claude.' : 'Lagi ngoding.';
    return music ? 'Lagi dengerin musik.' : 'Lagi di depan laptop.';
}

function ago(seconds: number) {
    if (seconds < 1) return 'baru aja';
    return seconds < 60 ? `${seconds} detik lalu` : `${Math.floor(seconds / 60)} menit lalu`;
}

function elapsed(since: string, now: string) {
    const minutes = Math.max(0, Math.floor((Date.parse(now) - Date.parse(since)) / 60_000));
    const hours = Math.floor(minutes / 60);

    if (hours > 0) return `${hours}j ${minutes % 60}m`;
    return minutes > 0 ? `${minutes}m` : 'baru aja';
}
