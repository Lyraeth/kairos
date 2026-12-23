import { createContext, type ReactNode, use, useEffect, useState } from 'react';

import { type Language, type Text, texts } from '@/lib/text';

const storageKey = 'language';

const languages: { id: Language; name: string }[] = [
    { id: 'id', name: 'Bahasa Indonesia' },
    { id: 'en', name: 'English' },
];

const LanguageContext = createContext<{ language: Language; choose: (language: Language) => void }>({
    language: 'id',
    choose: () => {},
});

/** Starts in the language chosen earlier, or else the browser's. */
export function LanguageProvider({ children }: { children: ReactNode }) {
    const [language, setLanguage] = useState(preferredLanguage);

    useEffect(() => {
        document.documentElement.lang = language;
    }, [language]);

    const choose = (chosen: Language) => {
        setLanguage(chosen);

        try {
            localStorage.setItem(storageKey, chosen);
        } catch {
            // Storage can be blocked, and the choice then lasts until the page closes.
        }
    };

    return <LanguageContext value={{ language, choose }}>{children}</LanguageContext>;
}

export function useText(): Text {
    return texts[use(LanguageContext).language];
}

export function LanguageSwitch() {
    const { language, choose } = use(LanguageContext);

    return (
        <div role="group" aria-label={texts[language].chooseLanguage} className="-mx-1.5 flex items-center">
            {languages.map(({ id, name }, index) => (
                <span key={id} className="flex items-center">
                    {index > 0 && <span aria-hidden="true">/</span>}
                    <button
                        type="button"
                        lang={id}
                        aria-label={name}
                        aria-pressed={id === language}
                        onClick={() => choose(id)}
                        className="cursor-pointer px-1.5 py-1 uppercase underline-offset-4 outline-ring hover:text-foreground focus-visible:outline-2 aria-pressed:text-foreground aria-pressed:underline"
                    >
                        {id}
                    </button>
                </span>
            ))}
        </div>
    );
}

function preferredLanguage(): Language {
    if (typeof window === 'undefined') return 'id';

    try {
        const chosen = localStorage.getItem(storageKey);
        if (chosen === 'id' || chosen === 'en') return chosen;
    } catch {
        // Storage can be blocked, so follow the browser instead.
    }

    return /^(id|in)\b/i.test(navigator.language) ? 'id' : 'en';
}
