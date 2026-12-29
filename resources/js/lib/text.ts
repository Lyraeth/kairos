import type { Assistant, MascotKind, Presence, Season, Tool } from '@/types/presence';

export type Language = 'id' | 'en';

export type Topic =
    | 'asleep'
    | 'away'
    | 'waiting'
    | 'supervising'
    | 'coding'
    | 'codingToMusic'
    | 'music'
    | 'crowd'
    | 'idle';

export type Connection = 'connecting' | 'live' | 'polling' | 'lost';

type Rows = 'coding' | 'limits' | 'codexLimits' | 'tokens' | 'music' | 'app';

export const toolNames: Record<Tool, string> = { claude: 'Claude', codex: 'Codex' };

function activeTools({ assistants, state }: Presence) {
    const active = assistants.filter(({ activity }) =>
        state === 'away' ? activity === 'working' : activity !== 'idle',
    );
    return [...new Set(active.map(({ tool }) => toolNames[tool]))];
}

export interface Text {
    states: Record<Presence['state'], string>;
    connections: Record<Connection, string>;
    viewers: (count: number) => string;
    rows: Record<Rows, string>;
    activities: Record<Assistant['activity'], string>;
    privateProject: string;
    fiveHours: string;
    weekly: string;
    justNow: string;
    duration: (minutes: number) => string;
    days: (days: number, hours: number) => string;
    /** Without a time left, the window resets any moment now. */
    resets: (left: string | null) => string;
    gained: (points: number) => string;
    today: (duration: string, isOnline: boolean) => string;
    tokensWritten: (count: number) => string;
    tokensProcessed: (count: number) => string;
    headline: (presence: Presence) => string;
    errorMessage: (status: number) => string;
    madeWith: string;
    feedback: string;
    chooseLanguage: string;
    membersOnline: (online: number, total: number) => string;
    emptyRoom: string;
    rooms: string;
    allRooms: string;
    /** Goes before the command that opens a room. */
    noRooms: string;
    greetMascot: string;
    /** Lines stay under about 36 characters, so they fit on one row on a phone. */
    mascotLines: (ai: string) => Record<Topic, [string, string, string]>;
    mascotAppLine: (app: string) => string;
    mascotSeasonLines: Record<Season, string[]>;
    mascotCries: Record<MascotKind, string>;
    mascotReplies: (cry: string) => string[];
    mascotSleepyReplies: string[];
}

const id: Text = {
    states: { online: 'Online', away: 'AFK', offline: 'Offline' },
    connections: {
        connecting: 'Menyambung',
        live: 'Live',
        polling: 'Diperbarui tiap 10 detik',
        lost: 'Koneksi terputus, mencoba lagi',
    },
    viewers: (count) => `${count} lagi liat`,
    rows: {
        coding: 'Ngoding',
        limits: 'Limit Claude',
        codexLimits: 'Limit Codex',
        tokens: 'Token Claude',
        music: 'Musik',
        app: 'Aplikasi',
    },
    activities: { working: 'lagi kerja', permission: 'minta izin', idle: 'lagi jeda', waiting: 'nunggu jawaban' },
    privateProject: 'project privat',
    fiveHours: '5 jam',
    weekly: 'Mingguan',
    justNow: 'baru aja',
    duration: (minutes) => (minutes < 60 ? `${minutes}m` : `${Math.floor(minutes / 60)}j ${minutes % 60}m`),
    days: (days, hours) => `${days}h ${hours}j`,
    resets: (left) => (left ? `reset ${left} lagi` : 'reset sebentar lagi'),
    gained: (points) => `+${points}% prompt terakhir`,
    today: (duration, isOnline) => `${isOnline ? '' : 'online '}${duration} hari ini`,
    tokensWritten: (count) => `${compact(count, 'id')} ditulis hari ini`,
    tokensProcessed: (count) => `${compact(count, 'id')} diproses, termasuk konteks yang dibaca ulang`,
    headline: (presence) => {
        const { state, coding, music, app } = presence;
        const tools = activeTools(presence);
        if (state === 'offline') return 'Lagi nggak di depan laptop.';
        if (state === 'away')
            return tools.length > 0 ? `Pergi sebentar, ${tools.join(' dan ')} masih kerja.` : 'Pergi sebentar.';

        const activity = coding
            ? `ngoding${tools.length ? ` bareng ${tools.join(' dan ')}` : ''}`
            : app && `buka ${app.name}`;

        if (activity) return `Lagi ${activity}${music ? ' sambil dengerin musik' : ''}.`;
        return music ? 'Lagi dengerin musik.' : 'Lagi di depan laptop.';
    },
    errorMessage: (status) => {
        if (status === 401 || status === 403) return 'Kamu nggak punya akses ke sini.';
        if (status === 404) return 'Halamannya nggak ketemu.';
        if (status === 419) return 'Halamannya kedaluwarsa, coba muat ulang.';
        if (status === 429) return 'Kebanyakan permintaan, coba lagi sebentar lagi.';
        if (status === 503) return 'Lagi nggak bisa diakses, coba lagi nanti.';
        return status >= 500 ? 'Ada yang rusak di server.' : 'Permintaannya nggak bisa diproses.';
    },
    madeWith: 'dibuat dengan kairos',
    feedback: 'masukan',
    chooseLanguage: 'Pilih bahasa',
    membersOnline: (online, total) => `${online} dari ${total} online`,
    emptyRoom: 'Belum ada yang gabung.',
    rooms: 'Room',
    allRooms: 'semua room',
    noRooms: 'Belum ada room yang kebuka di browser ini. Kalau kamu anggota, ambil link masuknya di komputermu:',
    greetMascot: 'Sapa mascot',
    mascotLines: (ai) => ({
        asleep: ['zzz', 'zzz... semicolon... zzz', 'zzz... jangan deploy dulu...'],
        away: ['bentar, dia lagi keluar', 'gua yang jaga laptopnya', 'kopinya masih anget, bentar lagi'],
        waiting: [`eh, ${ai} nungguin tuh`, `${ai} nanya, belum dijawab`, `halo? ${ai} butuh jawaban nih`],
        supervising: [`${ai} yang ngetik, gua ngawasin`, 'gua mandornya di sini', `${ai} kerja, gua yang capek`],
        coding: ['satu bug lagi, janji', 'di laptop gua jalan kok', 'jangan diajak ngobrol, lagi fokus'],
        codingToMusic: ['ngoding pake backsound, mantap', 'bug-nya ikut goyang', 'ngetiknya ngikutin beat'],
        music: ['volumenya naikin dikit', 'lagu ini enak juga', 'gua goyang dikit, jangan liat'],
        crowd: ['eh, rame nih', 'banyak yang ngintip, gua jadi malu', 'ssst, kita lagi ditonton'],
        idle: ['lagi santai aja', 'klik gua kalau berani', 'enaknya ngapain ya'],
    }),
    mascotAppLine: (app) => `${app} mulu dari tadi`,
    mascotSeasonLines: {
        christmas: ['topinya kegedean dikit', 'kadonya boleh taruh di sini', 'jangan deploy pas liburan ya'],
        newyear: ['resolusi gua: tidur lebih banyak', 'selamat tahun baru!', 'tahun baru, bug-nya masih yang lama'],
    },
    mascotCries: {
        cat: 'mew!',
        fox: 'yip!',
        duck: 'kwek!',
        owl: 'hu-huu!',
        chicken: 'petok!',
        cow: 'mooo!',
        goat: 'mbeeek!',
        deer: 'ngiik!',
        monkey: 'uu-aa!',
        capybara: 'nguik!',
    },
    mascotReplies: (cry) => [`${cry} geli tau`, 'iya, iya, gua di sini', cry, 'sekali lagi gua gigit'],
    mascotSleepyReplies: ['hmm... 5 menit lagi', 'hmm? bukan gua yang push...', 'ssst... zzz'],
};

const en: Text = {
    states: { online: 'Online', away: 'AFK', offline: 'Offline' },
    connections: {
        connecting: 'Connecting',
        live: 'Live',
        polling: 'Updated every 10 seconds',
        lost: 'Connection lost, trying again',
    },
    viewers: (count) => `${count} watching`,
    rows: {
        coding: 'Coding',
        limits: 'Claude limits',
        codexLimits: 'Codex limits',
        tokens: 'Claude tokens',
        music: 'Music',
        app: 'App',
    },
    activities: {
        working: 'working',
        permission: 'waiting for approval',
        idle: 'idle',
        waiting: 'waiting for an answer',
    },
    privateProject: 'private project',
    fiveHours: '5 hours',
    weekly: 'Weekly',
    justNow: 'just now',
    duration: (minutes) => (minutes < 60 ? `${minutes}m` : `${Math.floor(minutes / 60)}h ${minutes % 60}m`),
    days: (days, hours) => `${days}d ${hours}h`,
    resets: (left) => (left ? `resets in ${left}` : 'resets soon'),
    gained: (points) => `+${points}% last prompt`,
    today: (duration, isOnline) => `${isOnline ? '' : 'online '}${duration} today`,
    tokensWritten: (count) => `${compact(count, 'en')} written today`,
    tokensProcessed: (count) => `${compact(count, 'en')} processed, including context read again`,
    headline: (presence) => {
        const { state, coding, music, app } = presence;
        const tools = activeTools(presence);
        if (state === 'offline') return 'Not at the laptop right now.';
        if (state === 'away')
            return tools.length > 0
                ? `Away for a bit, ${tools.join(' and ')} ${tools.length === 1 ? 'is' : 'are'} still working.`
                : 'Away for a bit.';

        const activity = coding
            ? `Coding${tools.length ? ` with ${tools.join(' and ')}` : ''}`
            : app && `Using ${app.name}`;

        if (activity) return `${activity}${music ? ' while listening to music' : ''}.`;
        return music ? 'Listening to music.' : 'At the laptop.';
    },
    errorMessage: (status) => {
        if (status === 401 || status === 403) return "You don't have access to this page.";
        if (status === 404) return 'Page not found.';
        if (status === 419) return 'This page has expired, try reloading it.';
        if (status === 429) return 'Too many requests, try again in a moment.';
        if (status === 503) return 'Unavailable right now, try again later.';
        return status >= 500 ? 'Something broke on the server.' : "This request couldn't be processed.";
    },
    madeWith: 'made with kairos',
    feedback: 'feedback',
    chooseLanguage: 'Choose a language',
    membersOnline: (online, total) => `${online} of ${total} online`,
    emptyRoom: 'Nobody has joined yet.',
    rooms: 'Rooms',
    allRooms: 'all rooms',
    noRooms: 'No room is open in this browser yet. If you are a member, get a link on your computer:',
    greetMascot: 'Greet the mascot',
    mascotLines: (ai) => ({
        asleep: ['zzz', 'zzz... semicolon... zzz', "zzz... don't deploy yet..."],
        away: ['back soon, probably', "I'm guarding the laptop", 'the coffee is still warm'],
        waiting: [`psst, ${ai} is waiting`, `${ai} asked something`, `hello? ${ai} needs an answer`],
        supervising: [`${ai} types, I supervise`, "I'm the manager here", `${ai} works, I get tired`],
        coding: ['one more bug, promise', 'it works on my laptop', 'shh, deep focus'],
        codingToMusic: ['coding with a soundtrack, nice', 'even the bugs are dancing', 'typing to the beat'],
        music: ['turn it up a little', 'this one is pretty good', "I'm dancing, don't look"],
        crowd: ['oh, we have company', "so many eyes, I'm shy", 'psst, we are being watched'],
        idle: ['just chilling', 'click me if you dare', 'what should we do now'],
    }),
    mascotAppLine: (app) => `${app} again, huh`,
    mascotSeasonLines: {
        christmas: ['this hat is a bit big', 'presents go right here', 'no deploys over the holidays'],
        newyear: ['my resolution: more naps', 'happy new year!', 'new year, same old bugs'],
    },
    mascotCries: {
        cat: 'mew!',
        fox: 'yip!',
        duck: 'quack!',
        owl: 'hoo-hoo!',
        chicken: 'cluck!',
        cow: 'mooo!',
        goat: 'meeeh!',
        deer: 'eep!',
        monkey: 'ooh-ooh!',
        capybara: 'wheek!',
    },
    mascotReplies: (cry) => [`${cry} that tickles`, "yes, yes, I'm here", cry, 'do that again and I bite'],
    mascotSleepyReplies: ['hmm... 5 more minutes', "hmm? I didn't push that...", 'shh... zzz'],
};

export const texts: Record<Language, Text> = { id, en };

function compact(count: number, language: Language) {
    return new Intl.NumberFormat(language, { notation: 'compact', maximumFractionDigits: 1 }).format(count);
}
