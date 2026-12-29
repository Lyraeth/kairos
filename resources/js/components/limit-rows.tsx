import { useText } from '@/components/language';
import { Reveal } from '@/components/motion';
import { Row } from '@/components/presence';
import type { Text } from '@/lib/text';
import type { Limits, LimitWindow } from '@/types/presence';

interface Props {
    claude: Limits | null;
    codex: Limits | null;
    now: string;
}

export function LimitRows({ claude, codex, now }: Props) {
    const text = useText();

    return (
        <>
            <LimitRow label={text.rows.limits} limits={claude} now={now} />
            <LimitRow label={text.rows.codexLimits} limits={codex} now={now} />
        </>
    );
}

function LimitRow({ label, limits, now }: { label: string; limits: Limits | null; now: string }) {
    const text = useText();
    const current = (window?: LimitWindow | null) =>
        window && Date.parse(window.resets_at) > Date.parse(now) ? window : null;
    const five = current(limits?.five_hour);
    const weekly = current(limits?.seven_day);
    const shown = five || weekly ? { five, weekly, gained: limits?.gained_since_prompt } : null;

    return (
        <Reveal value={shown}>
            {({ five, weekly, gained }) => (
                <Row label={label}>
                    <span className="grid gap-3">
                        {five && <Limit label={text.fiveHours} window={five} gained={gained} now={now} />}
                        {weekly && <Limit label={text.weekly} window={weekly} now={now} />}
                    </span>
                </Row>
            )}
        </Reveal>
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
    const color = used_percentage >= 90 ? 'bg-red-500' : used_percentage >= 70 ? 'bg-yellow-500' : 'bg-green-500';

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
            <span aria-hidden="true" className="h-1 bg-border">
                <span
                    className={`block h-full origin-left ${color} motion-safe:transition-transform motion-safe:duration-1000`}
                    style={{ transform: `scaleX(${used_percentage / 100})` }}
                />
            </span>
        </span>
    );
}

function remaining(text: Text, until: string, now: string) {
    const minutes = Math.floor((Date.parse(until) - Date.parse(now)) / 60_000);
    const hours = Math.floor(minutes / 60);

    if (minutes < 1) return null;
    return hours >= 24 ? text.days(Math.floor(hours / 24), hours % 24) : text.duration(minutes);
}
