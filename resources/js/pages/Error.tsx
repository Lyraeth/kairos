import { Head } from '@inertiajs/react';

import { LanguageProvider, useText } from '@/components/language';

interface Props {
    error: {
        status: number;
        message: string;
    };
}

export default function Error({ error }: Props) {
    return (
        <LanguageProvider>
            <ErrorPage status={error.status} />
        </LanguageProvider>
    );
}

function ErrorPage({ status }: { status: number }) {
    const message = useText().errorMessage(status);

    return (
        <>
            <Head title={`${status} · ${message}`} />

            <div className="flex min-h-screen items-center justify-center px-6">
                <main className="flex items-center gap-4 text-muted-foreground">
                    <span className="border-r pr-4 font-pixel text-2xl text-foreground">{status}</span>
                    <p className="text-sm">{message}</p>
                </main>
            </div>
        </>
    );
}
