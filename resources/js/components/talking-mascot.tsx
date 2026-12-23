import { useEffect, useRef, useState } from 'react';
import { flushSync } from 'react-dom';

import { useText } from '@/components/language';
import { Mascot, type Pose } from '@/components/mascot';
import { Fade } from '@/components/motion';
import { speak } from '@/lib/mascot-voice';
import type { Text, Topic } from '@/lib/text';
import type { MascotKind, Presence, Season } from '@/types/presence';

const lineMilliseconds = 12_000;
const replyMilliseconds = 4_000;

const hop: Keyframe[] = [0, -8, -12, -8, 0].map((offset) => ({ transform: `translateY(${offset}px)` }));

const standing: Keyframe = { transform: 'none' };
const crouching: Keyframe = { transform: 'scaleY(0.7)' };

interface Props {
    presence: Presence;
    pose: Pose;
    season: Season | null;
    /** `null` unless the owner shares it, and the mascot must then not hint at it. */
    viewers: number | null;
}

/** The mascot, commenting on what its owner is doing and answering when clicked. */
export function TalkingMascot({ presence, pose, season, viewers }: Props) {
    const text = useText();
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

    const choices = isReply ? repliesFor(text, mascot, isAsleep) : linesFor(text, presence, season, viewers);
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
                aria-label={text.greetMascot}
                className="w-24 cursor-pointer outline-offset-4 outline-ring focus-visible:outline-2 sm:w-36"
            >
                <ChangingMascot kind={mascot} pose={pose} season={season} />
            </button>
        </>
    );
}

/** Crouches with its eyes closed, changes, and stands up again. */
function ChangingMascot({ kind, pose, season }: { kind: MascotKind; pose: Pose; season: Season | null }) {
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
            <Mascot kind={shown.kind} pose={shown.pose} season={season} isBlinking={isChanging} />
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
function linesFor(text: Text, presence: Presence, season: Season | null, viewers: number | null) {
    const topics = topicsFor(presence);
    if (presence.state !== 'offline' && viewers !== null && viewers > 1) topics.push('crowd');

    const { state, app } = presence;
    const appLines = state === 'online' && app ? [text.mascotAppLine(app.name)] : [];

    const seasonLines = state !== 'offline' && season ? text.mascotSeasonLines[season] : [];

    return [
        ...seasonLines.slice(0, 1),
        ...([0, 1, 2] as const).flatMap((round) => topics.map((topic) => text.mascotLines[topic][round])),
        ...appLines,
        ...seasonLines.slice(1),
    ];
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

function repliesFor(text: Text, mascot: MascotKind, isAsleep: boolean) {
    return isAsleep ? text.mascotSleepyReplies : text.mascotReplies(text.mascotCries[mascot]);
}
