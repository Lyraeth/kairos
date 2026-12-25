import { Head, Link, usePoll } from '@inertiajs/react';

import { LanguageProvider, LanguageSwitch, useText } from '@/components/language';
import { Corners } from '@/components/presence';
import { useNewestVersion } from '@/lib/live';

interface Props {
    /** Only the ones this browser may open. */
    rooms: { slug: string; name: string; online: number; total: number }[];
}

const refreshMilliseconds = 10_000;

export default function Index(props: Props) {
    return (
        <LanguageProvider>
            <RoomsPage {...props} />
        </LanguageProvider>
    );
}

function RoomsPage({ rooms }: Props) {
    const text = useText();
    usePoll(refreshMilliseconds, { only: ['rooms'] });
    useNewestVersion();

    return (
        <>
            <Head title={text.rooms} />

            <div className="flex min-h-dvh flex-col px-4 sm:px-8">
                <main className="mx-auto flex w-full max-w-2xl grow flex-col justify-center border-x">
                    <h1 className="p-5 font-pixel text-4xl leading-none sm:p-8 sm:text-5xl">{text.rooms}</h1>

                    <div className="relative border-y bg-card">
                        <Corners />
                        {rooms.length === 0 && (
                            <div className="grid gap-3 p-5 text-sm text-pretty text-muted-foreground sm:p-8">
                                <p>{text.noRooms}</p>
                                <code className="justify-self-start border px-3 py-1.5 text-foreground">
                                    kairos room open
                                </code>
                            </div>
                        )}
                        <ul className="divide-y">
                            {rooms.map(({ slug, name, online, total }) => (
                                <li key={slug}>
                                    <Link
                                        href={`/rooms/${slug}`}
                                        className="group flex items-center justify-between gap-6 p-5 -outline-offset-2 outline-ring hover:bg-background focus-visible:outline-2 sm:px-8"
                                    >
                                        <span className="grid min-w-0 gap-1.5">
                                            <span className="font-pixel text-2xl leading-none wrap-anywhere">
                                                {name}
                                            </span>
                                            <span className="flex items-center gap-2 text-xs text-muted-foreground tabular-nums">
                                                <span
                                                    aria-hidden="true"
                                                    className={`size-2 ${online > 0 ? 'bg-primary' : 'border border-muted-foreground'}`}
                                                />
                                                {text.membersOnline(online, total)}
                                            </span>
                                        </span>
                                        <span
                                            aria-hidden="true"
                                            className="text-muted-foreground group-hover:text-primary"
                                        >
                                            →
                                        </span>
                                    </Link>
                                </li>
                            ))}
                        </ul>
                    </div>

                    <footer className="flex justify-end px-5 py-3 text-xs text-muted-foreground sm:px-8">
                        <LanguageSwitch />
                    </footer>
                </main>
            </div>
        </>
    );
}
