import { useEffect, useRef, useState } from 'react';
import { flushSync } from 'react-dom';

import { Mascot, type Pose } from '@/components/mascot';
import { Fade } from '@/components/motion';
import { speak } from '@/lib/mascot-voice';
import type { MascotKind, Presence } from '@/types/presence';

type Topic = 'asleep' | 'away' | 'waiting' | 'supervising' | 'coding' | 'codingToMusic' | 'music' | 'idle';

const lineMilliseconds = 12_000;
const replyMilliseconds = 4_000;

// Lines stay under about 36 characters, so they fit on one row on a phone.
const lines: Record<Topic, [string, string, string]> = {
    asleep: ['zzz', 'zzz... semicolon... zzz', 'zzz... jangan deploy dulu...'],
    away: ['bentar, dia lagi keluar', 'gua yang jaga laptopnya', 'kopinya masih anget, bentar lagi'],
    waiting: ['eh, Claude nungguin tuh', 'Claude nanya, belum dijawab', 'halo? Claude butuh jawaban nih'],
    supervising: ['Claude yang ngetik, gua ngawasin', 'gua mandornya di sini', 'Claude kerja, gua yang capek'],
    coding: ['satu bug lagi, janji', 'di laptop gua jalan kok', 'jangan diajak ngobrol, lagi fokus'],
    codingToMusic: ['ngoding pake backsound, mantap', 'bug-nya ikut goyang', 'ngetiknya ngikutin beat'],
    music: ['volumenya naikin dikit', 'lagu ini enak juga', 'gua goyang dikit, jangan liat'],
    idle: ['lagi santai aja', 'klik gua kalau berani', 'enaknya ngapain ya'],
};

const cries: Record<MascotKind, string> = { cat: 'mew!', fox: 'yip!', duck: 'kwek!' };

const sleepyReplies = ['hmm... 5 menit lagi', 'hmm? bukan gua yang push...', 'ssst... zzz'];

const hop: Keyframe[] = [0, -8, -12, -8, 0].map((offset) => ({ transform: `translateY(${offset}px)` }));

const standing: Keyframe = { transform: 'none' };
const crouching: Keyframe = { transform: 'scaleY(0.7)' };

/** The mascot, commenting on what its owner is doing and answering when clicked. */
export function TalkingMascot({ presence, pose }: { presence: Presence; pose: Pose }) {
    const { mascot } = presence.profile;
    const isAsleep = presence.state === 'offline';
    const button = useRef<HTMLButtonElement>(null);
    const [{ turn, isReply }, setSpeech] = useState({ turn: 0, isReply: false });

    useEffect(() => {
        const next = setTimeout(
            () => setSpeech({ turn: turn + 1, isReply: false }),
            isReply ? replyMilliseconds : lineMilliseconds,
        );

        return () => clearTimeout(next);
    }, [turn, isReply]);

    const choices = isReply ? repliesFor(mascot, isAsleep) : linesFor(presence);
    const line = choices[turn % choices.length] ?? '';

    const answer = () => {
        setSpeech({ turn: turn + 1, isReply: true });
        speak(mascot, isAsleep);

        if (!isAsleep && !prefersReducedMotion()) {
            button.current?.animate(hop, { duration: 260, easing: 'steps(2)' });
        }
    };

    return (
        <>
            <p
                aria-live={isReply ? 'polite' : 'off'}
                className="relative col-span-2 justify-self-start border bg-card px-3 py-1.5 text-xs"
            >
                <Fade id={line}>{line}</Fade>
                <BubbleTail />
            </p>
            <button
                ref={button}
                type="button"
                onClick={answer}
                aria-label="Sapa mascot"
                className="w-24 cursor-pointer outline-offset-4 outline-ring focus-visible:outline-2 sm:w-36"
            >
                <ChangingMascot kind={mascot} pose={pose} />
            </button>
        </>
    );
}

/** Crouches with its eyes closed, changes, and stands up again. */
function ChangingMascot({ kind, pose }: { kind: MascotKind; pose: Pose }) {
    const frame = useRef<HTMLSpanElement>(null);
    const [shown, setShown] = useState({ kind, pose });
    const isChanging = shown.kind !== kind || shown.pose !== pose;

    useEffect(() => {
        const element = frame.current;
        if (!element || !isChanging) return;

        const crouch = element.animate([standing, crouching], {
            duration: prefersReducedMotion() ? 0 : 140,
            easing: 'steps(3)',
            fill: 'forwards',
        });

        crouch.onfinish = () => {
            flushSync(() => setShown({ kind, pose }));
            crouch.cancel();
            if (!prefersReducedMotion()) element.animate([crouching, standing], { duration: 160, easing: 'steps(3)' });
        };

        return () => {
            crouch.onfinish = null;
            crouch.cancel();
        };
    }, [kind, pose, isChanging]);

    return (
        <span ref={frame} className="block origin-bottom">
            <Mascot kind={shown.kind} pose={shown.pose} isBlinking={isChanging} />
        </span>
    );
}

function prefersReducedMotion() {
    return matchMedia('(prefers-reduced-motion: reduce)').matches;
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

/** Takes turns between everything going on, so no topic is repeated while another one waits. */
function linesFor(presence: Presence) {
    const topics = topicsFor(presence);
    const { state, app } = presence;
    const appLines = state === 'online' && app ? [`${app.name} mulu dari tadi`] : [];

    return [...([0, 1, 2] as const).flatMap((round) => topics.map((topic) => lines[topic][round])), ...appLines];
}

function topicsFor({ state, coding, claude, music }: Presence): Topic[] {
    if (state === 'offline') return ['asleep'];
    if (state === 'away') return ['away'];

    const topics: Topic[] = [];
    if (claude) topics.push(claude.activity === 'waiting' ? 'waiting' : 'supervising');
    if (coding) topics.push('coding');
    if (music) topics.push(coding ? 'codingToMusic' : 'music');

    return topics.length > 0 ? topics : ['idle'];
}

function repliesFor(mascot: MascotKind, isAsleep: boolean) {
    const cry = cries[mascot];

    return isAsleep ? sleepyReplies : [`${cry} geli tau`, 'iya, iya, gua di sini', cry, 'sekali lagi gua gigit'];
}
