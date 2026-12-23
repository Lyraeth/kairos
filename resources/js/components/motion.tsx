import { type ReactNode, useEffect, useState } from 'react';

const closeMilliseconds = 300;

/** Slides open when there is a value and closed when there is none, then removes the old value from the page. */
export function Reveal<Value>({ value, children }: { value: Value | null; children: (value: Value) => ReactNode }) {
    const [shown, setShown] = useState(value);
    const isOpen = value !== null;

    if (isOpen && value !== shown) setShown(value);

    useEffect(() => {
        if (isOpen) return;

        const closed = setTimeout(() => setShown(null), closeMilliseconds);
        return () => clearTimeout(closed);
    }, [isOpen]);

    return (
        <div
            inert={!isOpen}
            className={`grid ease-out motion-safe:transition-[grid-template-rows,opacity] motion-safe:duration-300 ${
                isOpen ? 'grid-rows-[1fr]' : 'grid-rows-[0fr] opacity-0'
            }`}
        >
            <div className="min-h-0 overflow-hidden">{shown !== null && children(shown)}</div>
        </div>
    );
}

/** Fades its content in whenever `id` changes, but not when the page first loads. */
export function Fade({ id, children }: { id: string; children: ReactNode }) {
    const [current, setCurrent] = useState({ id, hasChanged: false });

    if (id !== current.id) setCurrent({ id, hasChanged: true });

    return (
        <span key={id} className={`block ${current.hasChanged ? 'motion-safe:animate-appear' : ''}`}>
            {children}
        </span>
    );
}
