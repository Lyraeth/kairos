import type { ReactNode } from 'react';

import { LanguageSwitch, useText } from '@/components/language';
import { LanguageIcon, languageName } from '@/components/language-icon';
import type { Pose } from '@/components/mascot';
import { Fade, Reveal } from '@/components/motion';
import { type Connection, type Text, toolNames } from '@/lib/text';
import type { Assistant, Presence } from '@/types/presence';

export const offline: Omit<Presence, 'profile'> = {
    state: 'offline',
    online_minutes_today: null,
    note: null,
    coding: null,
    assistants: [],
    limits: null,
    codex_limits: null,
    tokens_today: null,
    music: null,
    app: null,
};

const activityColors: Record<Assistant['activity'], string> = {
    working: 'bg-blue-500/10',
    permission: 'bg-amber-400/15',
    waiting: 'bg-amber-400/15',
    idle: 'bg-neutral-500/10',
};

interface AssistantRowsProps {
    assistants: Assistant[];
    now: string;
    compact?: boolean;
}

export function AssistantRows({ assistants, now, compact }: AssistantRowsProps) {
    const text = useText();

    return (
        <Reveal value={assistants.length ? assistants : null}>
            {(sessions) =>
                sessions.map(({ tool, activity, project, since }, index) => (
                    <Row
                        key={`${tool}-${index}`}
                        id={[tool, activity, project].join()}
                        label={toolNames[tool]}
                        compact={compact}
                        activity={activity}
                        duration={elapsed(text, since, now)}
                    >
                        {text.activities[activity]}
                        {(!compact || project) && <Detail>{project ?? text.privateProject}</Detail>}
                    </Row>
                ))
            }
        </Reveal>
    );
}

interface RowProps {
    label: string;
    /** Changes whenever the content does, but not with the duration. */
    id?: string;
    compact?: boolean;
    activity?: Assistant['activity'];
    duration?: string;
    children: ReactNode;
}

export function Row({ label, id, compact, activity, duration, children }: RowProps) {
    const layout = compact
        ? 'grid-cols-[5rem_1fr_auto] py-2.5 text-xs'
        : 'grid-cols-[5.5rem_1fr_auto] py-4 text-sm sm:grid-cols-[8rem_1fr_auto] sm:px-8';

    return (
        <dl className={`grid gap-3 border-t px-5 ${layout} ${activity ? activityColors[activity] : ''}`}>
            <dt className="text-muted-foreground">{label}</dt>
            <dd className={`min-w-0 wrap-anywhere ${duration ? '' : 'col-span-2'}`}>
                {id === undefined ? children : <Fade id={id}>{children}</Fade>}
            </dd>
            {duration && <dd className="text-muted-foreground tabular-nums">{duration}</dd>}
        </dl>
    );
}

export function CodingDetails({ coding }: { coding: NonNullable<Presence['coding']> }) {
    const text = useText();
    const { is_private, editor, language } = coding;
    const project = coding.project ?? (is_private ? text.privateProject : null);
    const details = [languageName(language), project && editor].filter(Boolean).join(' · ');

    return (
        <span className="flex gap-2.5">
            <LanguageIcon id={language} className="mt-0.5 size-4 shrink-0" />
            <span className="min-w-0">
                {project ?? editor ?? text.privateProject}
                {details && <Detail>{details}</Detail>}
            </span>
        </span>
    );
}

export function Detail({ children }: { children: ReactNode }) {
    return <span className="block text-muted-foreground">{children}</span>;
}

export function StateDot({ state }: { state: Presence['state'] }) {
    const fill = { online: 'bg-primary', away: 'border border-primary', offline: 'border border-muted-foreground' };

    return <span className={`size-2 ${fill[state]}`} />;
}

const topCorners = ['-top-1 -left-1', '-top-1 -right-1'];
const bottomCorners = ['-bottom-1 -left-1', '-right-1 -bottom-1'];

export function Corners({ edge }: { edge?: 'top' }) {
    return (edge === 'top' ? topCorners : [...topCorners, ...bottomCorners]).map((position) => (
        <span key={position} aria-hidden="true" className={`absolute size-[7px] border bg-background ${position}`} />
    ));
}

export function Footer({ connection, viewers }: { connection: Connection; viewers: number | null }) {
    const text = useText();

    return (
        <footer className="relative -mt-px flex flex-wrap items-center justify-between gap-x-6 gap-y-2 border-t px-5 py-3 text-xs text-muted-foreground sm:px-8">
            <Corners edge="top" />
            <span className="flex items-center gap-2">
                <span
                    aria-hidden="true"
                    className={`size-1.5 ${connection === 'live' ? 'bg-primary motion-safe:animate-live' : 'bg-border'}`}
                />
                {text.connections[connection]}
                {viewers !== null && <span className="tabular-nums">· {text.viewers(viewers)}</span>}
            </span>
            <span className="flex items-center gap-4">
                <FooterLink href="https://github.com/Lyraeth/kairos">{text.madeWith}</FooterLink>
                <FooterLink href="https://github.com/Lyraeth/kairos/issues">{text.feedback}</FooterLink>
                <LanguageSwitch />
            </span>
        </footer>
    );
}

function FooterLink({ href, children }: { href: string; children: ReactNode }) {
    return (
        <a
            href={href}
            target="_blank"
            rel="noreferrer"
            className="py-1 underline decoration-border underline-offset-4 outline-ring hover:text-foreground hover:decoration-current focus-visible:outline-2"
        >
            {children}
        </a>
    );
}

export function poseFor({ state, coding, music }: Presence): Pose {
    if (state === 'offline') return 'sleeping';
    if (state === 'away') return 'away';
    if (coding) return 'typing';
    return music ? 'music' : 'idle';
}

export function elapsed(text: Text, since: string, now: string) {
    const minutes = Math.max(0, Math.floor((Date.parse(now) - Date.parse(since)) / 60_000));

    return minutes > 0 ? text.duration(minutes) : text.justNow;
}
