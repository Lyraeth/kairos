import { useEffect, useRef, useState } from 'react';

import { Mascot, type Pose } from '@/components/mascot';
import { speak } from '@/lib/mascot-voice';
import type { MascotKind, Presence } from '@/types/presence';

type Mood = 'asleep' | 'away' | 'waiting' | 'supervising' | 'coding' | 'music' | 'idle';

const lineMilliseconds = 12_000;
const replyMilliseconds = 4_000;

// Lines stay under about 36 characters, so they fit on one row on a phone.
const lines: Record<Mood, string[]> = {
    asleep: ['zzz', 'zzz... semicolon... zzz', 'zzz... jangan deploy dulu...'],
    away: ['bentar, dia lagi keluar', 'gua yang jaga laptopnya', 'kopinya masih anget, bentar lagi'],
    waiting: ['eh, Claude nungguin tuh', 'Claude nanya, belum dijawab', 'halo? Claude butuh jawaban nih'],
    supervising: ['Claude yang ngetik, gua ngawasin', 'gua mandornya di sini', 'Claude kerja, gua yang capek'],
    coding: ['satu bug lagi, janji', 'di laptop gua jalan kok', 'jangan diajak ngobrol, lagi fokus'],
    music: ['volumenya naikin dikit', 'lagu ini enak juga', 'gua goyang dikit, jangan liat'],
    idle: ['lagi santai aja', 'klik gua kalau berani', 'enaknya ngapain ya'],
};

const cries: Record<MascotKind, string> = { cat: 'mew!', fox: 'yip!', duck: 'kwek!' };

const sleepyReplies = ['hmm... 5 menit lagi', 'hmm? bukan gua yang push...', 'ssst... zzz'];

const hop: Keyframe[] = [0, -8, -12, -8, 0].map((offset) => ({ transform: `translateY(${offset}px)` }));

/** The mascot, commenting on what its owner is doing and answering when clicked. */
export function TalkingMascot({ presence, pose }: { presence: Presence; pose: Pose }) {
    const { mascot } = presence.profile;
    const mood = moodFor(presence);
    const isAsleep = mood === 'asleep';
    const button = useRef<HTMLButtonElement>(null);
    const [{ turn, isReply }, setSpeech] = useState({ turn: 0, isReply: false });

    useEffect(() => {
        const next = setTimeout(
            () => setSpeech({ turn: turn + 1, isReply: false }),
            isReply ? replyMilliseconds : lineMilliseconds,
        );

        return () => clearTimeout(next);
    }, [turn, isReply]);

    const choices = isReply ? repliesFor(mascot, isAsleep) : lines[mood];

    const answer = () => {
        setSpeech({ turn: turn + 1, isReply: true });
        speak(mascot, isAsleep);

        if (!isAsleep && !matchMedia('(prefers-reduced-motion: reduce)').matches) {
            button.current?.animate(hop, { duration: 260, easing: 'steps(2)' });
        }
    };

    return (
        <>
            <p
                aria-live={isReply ? 'polite' : 'off'}
                className="relative col-span-2 justify-self-start border bg-card px-3 py-1.5 text-xs"
            >
                {choices[turn % choices.length]}
                <BubbleTail />
            </p>
            <button
                ref={button}
                type="button"
                onClick={answer}
                aria-label="Sapa mascot"
                className="w-24 cursor-pointer outline-offset-4 outline-ring focus-visible:outline-2 sm:w-36"
            >
                <Mascot kind={mascot} pose={pose} />
            </button>
        </>
    );
}

function BubbleTail() {
    return (
        <svg
            viewBox="0 0 8 8"
            shapeRendering="crispEdges"
            aria-hidden="true"
            className="absolute top-full left-6 -mt-px size-2"
        >
            <path d="M0 0h8v2h-2v2h-2v2h-2v2h-2z" className="fill-border" />
            <path d="M1 0h6v1h-2v2h-2v2h-2z" className="fill-card" />
        </svg>
    );
}

function moodFor({ state, coding, claude, music }: Presence): Mood {
    if (state === 'offline') return 'asleep';
    if (state === 'away') return 'away';
    if (claude) return claude.activity === 'waiting' ? 'waiting' : 'supervising';
    if (coding) return 'coding';
    return music ? 'music' : 'idle';
}

function repliesFor(mascot: MascotKind, isAsleep: boolean) {
    const cry = cries[mascot];

    return isAsleep ? sleepyReplies : [`${cry} geli tau`, 'iya, iya, gua di sini', cry, 'sekali lagi gua gigit'];
}
