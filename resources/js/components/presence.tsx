import type { ReactNode } from 'react';

import { LanguageSwitch, useText } from '@/components/language';
import { LanguageIcon, languageName } from '@/components/language-icon';
import type { Pose } from '@/components/mascot';
import type { Connection, Text } from '@/lib/text';
import type { Presence } from '@/types/presence';

export const offline: Omit<Presence, 'profile'> = {
    state: 'offline',
    online_minutes_today: null,
    note: null,
    coding: null,
    claude: null,
    limits: null,
    tokens_today: null,
    music: null,
    app: null,
};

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
