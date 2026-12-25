import { Head, Link } from '@inertiajs/react';
import type { ReactNode } from 'react';

import { LanguageProvider, useText } from '@/components/language';
import { Mascot } from '@/components/mascot';
import { Fade, Reveal } from '@/components/motion';
import { CodingDetails, Corners, elapsed, Footer, offline, poseFor, StateDot } from '@/components/presence';
import { useLive } from '@/lib/live';
import { sorted } from '@/lib/members';
import { toolNames } from '@/lib/text';
import type { Member, Presence, Season } from '@/types/presence';

interface Props {
    room: { slug: string; name: string };
    members: Member[];
    season: Season | null;
    now: string;
}

const refreshedProps = ['members', 'now', 'season'];

export default function Show(props: Props) {
    return (
        <LanguageProvider>
            <RoomPage {...props} />
        </LanguageProvider>
    );
}

function RoomPage(initial: Props) {
    const text = useText();
    const { room, members, season, now, connection } = useLive(
        initial,
        `/rooms/${initial.room.slug}/stream`,
        refreshedProps,
    );
    const isLost = connection === 'lost';
    const shown = sorted(
        isLost
            ? members.map(({ id, presence }) => ({ id, presence: { ...offline, profile: presence.profile } }))
            : members,
    );
    const online = shown.filter(({ presence }) => presence.state === 'online').length;

    return (
        <>
            <Head title={room.name} />

            <div className="flex min-h-dvh flex-col px-4 sm:px-8">
                <main className="mx-auto flex w-full max-w-7xl grow flex-col border-x">
                    <header className="flex flex-wrap items-baseline justify-between gap-x-6 gap-y-2 p-5 sm:p-8">
                        <div className="grid min-w-0 gap-3">
                            <Link
                                href="/rooms"
                                className="justify-self-start text-xs text-muted-foreground underline decoration-border underline-offset-4 outline-ring hover:text-foreground hover:decoration-current focus-visible:outline-2"
                            >
                                {text.allRooms}
                            </Link>
                            <h1 className="font-pixel text-4xl leading-none wrap-anywhere sm:text-5xl">{room.name}</h1>
                        </div>
                        <p className="text-sm text-muted-foreground tabular-nums">
                            {text.membersOnline(online, shown.length)}
                        </p>
                    </header>

                    <div className="relative grow border-y">
                        <Corners />
                        {shown.length === 0 && (
                            <p className="p-5 text-sm text-muted-foreground sm:p-8">{text.emptyRoom}</p>
                        )}
                        {/* The lines of neighbouring cards overlap, and so do the outer ones and the frame. */}
                        <ul className="-mr-px grid overflow-hidden sm:grid-cols-2 lg:grid-cols-3">
                            {shown.map(({ id, presence }) => (
                                <li key={id} className="-mt-px -ml-px border bg-card">
                                    <MemberCard presence={presence} season={season} now={now} />
                                </li>
                            ))}
                        </ul>
                    </div>

                    <Footer connection={connection} viewers={null} />
                </main>
            </div>
        </>
    );
}

function MemberCard({ presence, season, now }: { presence: Presence; season: Season | null; now: string }) {
    const text = useText();
    const { profile, state, note, coding, claude, music, app } = presence;
    const headline = note ?? text.headline(presence);

    return (
        <article className={state === 'offline' ? 'text-muted-foreground' : ''}>
            <header className="grid grid-cols-[auto_1fr] items-center gap-4 p-5">
                <span className={`w-16 ${state === 'offline' ? 'opacity-50' : ''}`}>
                    <Mascot
                        kind={profile.mascot}
                        pose={poseFor(presence)}
                        season={profile.hats === false ? null : season}
                    />
                </span>
                <div className="flex min-w-0 flex-col gap-1.5">
                    <h2 className="font-pixel text-2xl leading-none wrap-anywhere">{profile.name}</h2>
                    <p className="flex items-center gap-2 text-xs text-muted-foreground">
                        <StateDot state={state} />
                        <Fade id={state}>{text.states[state]}</Fade>
                    </p>
                    <p className="text-sm text-pretty wrap-anywhere text-muted-foreground">
                        <Fade id={headline}>{headline}</Fade>
                    </p>
                </div>
            </header>

            <Reveal value={coding}>
                {(coding) => (
                    <Fact label={text.rows.coding} duration={elapsed(text, coding.since, now)}>
                        <CodingDetails coding={coding} />
                    </Fact>
                )}
            </Reveal>
            <Reveal value={claude}>
                {(claude) => (
                    <Fact label={toolNames[claude.tool]} duration={elapsed(text, claude.since, now)}>
                        {claude.activity === 'working' ? text.working : text.waiting}
                    </Fact>
                )}
            </Reveal>
            <Reveal value={music}>
                {({ title, artist }) => (
                    <Fact label={text.rows.music}>{[title, artist].filter(Boolean).join(' · ')}</Fact>
                )}
            </Reveal>
            <Reveal value={app}>
                {(app) => (
                    <Fact label={text.rows.app} duration={elapsed(text, app.since, now)}>
                        {app.name}
                    </Fact>
                )}
            </Reveal>
        </article>
    );
}

function Fact({ label, duration, children }: { label: string; duration?: string; children: ReactNode }) {
    return (
        <dl className="grid grid-cols-[5rem_1fr_auto] gap-3 border-t px-5 py-2.5 text-xs">
            <dt className="text-muted-foreground">{label}</dt>
            <dd className={`min-w-0 wrap-anywhere ${duration ? '' : 'col-span-2'}`}>{children}</dd>
            {duration && <dd className="text-muted-foreground tabular-nums">{duration}</dd>}
        </dl>
    );
}
