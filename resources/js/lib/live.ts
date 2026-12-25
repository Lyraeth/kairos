import { router, usePoll } from '@inertiajs/react';
import { useEffect, useRef, useState } from 'react';

import { tabNumber } from '@/lib/tab';
import type { Connection } from '@/lib/text';

const refreshMilliseconds = 10_000;

// The server sends something at least every 10 seconds, so a longer silence means the connection is dead.
const silenceMilliseconds = 25_000;

/** Loads the page again once the server has a new version, which Inertia leaves alone in the background. */
export function useNewestVersion() {
    useEffect(
        () =>
            router.on('location', (event) => {
                if (event.detail.versionChange) window.location.reload();
            }),
        [],
    );
}

/**
 * Follows the live stream, and polls the given props while the stream is unavailable.
 *
 * Without a stream, the page stays as it is. `props` must stay the same array.
 */
export function useLive<Snapshot extends { now: string }>(initial: Snapshot, stream: string | null, props: string[]) {
    const [streamed, setStreamed] = useState<(Partial<Snapshot> & { now: string }) | null>(null);
    const [connection, setConnection] = useState<Connection>('connecting');
    const [attempt, setAttempt] = useState(0);
    const wasInterrupted = useRef(false);
    useNewestVersion();
    const isStreaming = connection === 'connecting' || connection === 'live';

    useEffect(() => {
        if (stream === null) return;

        const source = new EventSource(`${stream}?tab=${tabNumber()}`);
        let retry: ReturnType<typeof setTimeout>;

        const reconnectAfter = (milliseconds: number) => {
            clearTimeout(retry);
            retry = setTimeout(() => {
                wasInterrupted.current = true;
                setConnection((current) => (current === 'live' ? 'polling' : current));
                setAttempt((count) => count + 1);
            }, milliseconds);
        };

        source.addEventListener('update', (event: MessageEvent<string>) => {
            setStreamed(JSON.parse(event.data) as Partial<Snapshot> & { now: string });
            setConnection('live');
            reconnectAfter(silenceMilliseconds);
        });
        source.addEventListener('open', () => {
            // The server may be back with a new version of the page, which only a request finds out.
            if (wasInterrupted.current) router.reload({ only: props });
            wasInterrupted.current = false;
        });
        source.addEventListener('error', () => {
            wasInterrupted.current = true;
            setConnection((current) => (current === 'lost' ? current : 'polling'));
            reconnectAfter(refreshMilliseconds);
        });
        reconnectAfter(silenceMilliseconds);

        return () => {
            clearTimeout(retry);
            source.close();
        };
    }, [stream, props, attempt]);

    const { start, stop } = usePoll(
        refreshMilliseconds,
        {
            only: props,
            onSuccess: () => setConnection((current) => (current === 'lost' ? 'polling' : current)),
        },
        { autoStart: false },
    );

    useEffect(() => {
        if (stream === null || isStreaming) return;

        start();
        return stop;
    }, [stream, isStreaming, start, stop]);

    useEffect(() => {
        const markLost = () => {
            setConnection((current) => (current === 'live' ? current : 'lost'));
            return false;
        };
        const stopListening = [
            router.on('networkError', markLost),
            router.on('httpException', (event) => {
                // Someone removed from a room should see that, instead of the last status of everyone in it.
                if (event.detail.response.status === 403) window.location.reload();
                return markLost();
            }),
        ];

        return () => stopListening.forEach((stopEvent) => stopEvent());
    }, []);

    const isStreamNewer = streamed !== null && Date.parse(streamed.now) >= Date.parse(initial.now);

    return { ...initial, ...(isStreamNewer ? streamed : {}), connection };
}
