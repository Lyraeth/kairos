const key = 'kairos-tab';

let fallback: string | undefined;

/** A random number that lasts until the tab closes, so the server counts a refreshed tab once. */
export function tabNumber() {
    try {
        const number = sessionStorage.getItem(key) ?? randomNumber();
        sessionStorage.setItem(key, number);
        return number;
    } catch {
        // Browsers can block storage, and then the number only lasts until a refresh.
        return (fallback ??= randomNumber());
    }
}

function randomNumber() {
    return String(crypto.getRandomValues(new Uint32Array(1))[0]);
}
