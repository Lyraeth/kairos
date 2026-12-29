const codeKey = 'code';

// The code moves out of the address, so it isn't left in view or in a bookmark.
if (location.hash.length > 1) {
    sessionStorage.setItem(codeKey, location.hash.slice(1));
    history.replaceState(null, '', '/');
}

// The page is written in English, with the Indonesian for each of its texts here.
const indonesian = {
    'Kairos settings': 'Pengaturan kairos',
    Language: 'Bahasa',
    'Commands and this page': 'Perintah dan halaman ini',
    Profile: 'Profil',
    Name: 'Nama',
    Cat: 'Kucing',
    Fox: 'Rubah',
    Duck: 'Bebek',
    Owl: 'Burung hantu',
    Chicken: 'Ayam',
    Cow: 'Sapi',
    Goat: 'Kambing',
    Deer: 'Rusa',
    Monkey: 'Monyet',
    Capybara: 'Kapibara',
    Save: 'Simpan',
    'Status message': 'Pesan status',
    Message: 'Pesan',
    'having coffee': 'lagi ngopi',
    'Disappears after': 'Hilang setelah',
    Never: 'Tidak otomatis',
    '30 minutes': '30 menit',
    '1 hour': '1 jam',
    '2 hours': '2 jam',
    '8 hours': '8 jam',
    Set: 'Pasang',
    'Remove message': 'Hapus pesan',
    'On the page': 'Tampilan halaman',
    'The page shows you offline, with only your name and mascot':
        'Halaman tampil offline, cuma nama dan mascot yang terlihat',
    Music: 'Musik',
    'Title, artist, and position in the song': 'Judul, artis, dan posisi lagu',
    'Claude and Codex limits': 'Limit Claude dan Codex',
    '5-hour and weekly use': 'Pemakaian 5 jam dan mingguan',
    "Claude's tokens today": 'Token Claude hari ini',
    'How many were written and processed': 'Jumlah yang ditulis dan diproses',
    'Time online today': 'Total online hari ini',
    Viewers: 'Jumlah penonton',
    'How many have the page open, but not who they are': 'Berapa yang lagi buka halaman, tanpa info siapa',
    'Seasonal hats': 'Topi musiman',
    'The mascot dresses up for Christmas and New Year': 'Mascot pakai topi pas Natal dan Tahun Baru',
    'All apps': 'Semua aplikasi',
    'Except the ones hidden below': 'Kecuali yang disembunyikan di bawah',
    'Projects that may be named': 'Project yang namanya boleh tampil',
    'Every other project shows as "private project".': 'Project lain tampil sebagai "project privat".',
    'Show these names in rooms too': 'Tampilkan nama ini di room juga',
    'Off, rooms see every project as private': 'Kalau mati, semua project tampil privat di room',
    'Name to show': 'Nama yang tampil',
    'folder name': 'nama folder',
    Allow: 'Izinkan',
    'Allowed apps': 'Aplikasi yang diizinkan',
    'Add one with': 'Tambah lewat',
    'in the terminal.': 'di terminal.',
    'Hidden apps': 'Aplikasi yang disembunyikan',
    'App name': 'Nama aplikasi',
    Hide: 'Sembunyikan',
    'Saved, but:': 'Tersimpan, tapi:',
    'Saved and sent.': 'Tersimpan dan terkirim.',
    'Only this computer can open this page.': 'Cuma bisa dibuka dari laptop ini.',
    'Not connected. Run `kairos web` in the terminal again.':
        'Tidak terhubung. Jalankan `kairos web` lagi di terminal.',
    'Now:': 'Sekarang:',
    Now: 'Sekarang',
    'No message yet.': 'Belum ada pesan.',
    'disappears in': 'hilang dalam',
    'Make private': 'Jadikan privat',
    Remove: 'Hapus',
    'Show again': 'Tampilkan lagi',
    'None yet.': 'Belum ada.',
    min: 'menit',
    hr: 'jam',
};

const find = (selector) => document.querySelector(selector);
const switches = [...document.querySelectorAll('[data-change]')];
const pageTexts = collectTexts();
let shownProfile = '';
let language = 'en';

function say(message, isProblem = false) {
    find('#message').textContent = message;
    find('#message').classList.toggle('problem', isProblem);
}

function t(text) {
    return language === 'id' ? (indonesian[text] ?? text) : text;
}

/** Finds the page's own texts, each with a function that shows it in the current language. */
function collectTexts() {
    const texts = [...document.querySelectorAll('[placeholder]')].map((input) => {
        const english = input.placeholder;
        return () => (input.placeholder = t(english));
    });
    const walker = document.createTreeWalker(document.documentElement, NodeFilter.SHOW_TEXT);

    while (walker.nextNode()) {
        const node = walker.currentNode;
        const english = node.data.trim();

        if (english in indonesian) {
            const [before, after] = node.data.split(english);
            texts.push(() => (node.data = before + t(english) + after));
        }
    }

    return texts;
}

function speak(chosen) {
    if (chosen === language) return;

    language = chosen;
    document.documentElement.lang = chosen;
    for (const translate of pageTexts) translate();
}

/** Returns whether the server accepted the request. */
async function request(change) {
    try {
        const response = await fetch('/settings', {
            method: change ? 'POST' : 'GET',
            headers: { 'x-kairos-code': sessionStorage.getItem(codeKey) ?? '' },
            body: change && JSON.stringify(change),
        });
        const answer = await response.json();

        if (!response.ok) {
            say(answer.error, true);
            return false;
        }

        show(answer);
        if (answer.warning) say(`${t('Saved, but:')} ${answer.warning}`, true);
        else say(t(change ? 'Saved and sent.' : 'Only this computer can open this page.'));
        return true;
    } catch {
        say(t('Not connected. Run `kairos web` in the terminal again.'), true);
        return false;
    }
}

function show(settings) {
    speak(settings.language);
    find('#language').value = settings.language;

    for (const input of switches) input.checked = settings[input.dataset.change];

    // Leaves a name alone that is still being typed while another setting changes.
    const profile = JSON.stringify(settings.profile);
    if (profile !== shownProfile) {
        shownProfile = profile;
        find('#profile').elements.name.value = settings.profile.name;
        find('#profile').elements.mascot.value = settings.profile.mascot;
    }

    const { note } = settings;
    const expiry = note?.minutes_left ? ` (${t('disappears in')} ${duration(note.minutes_left)})` : '';
    find('#current-note').textContent = note ? `${t('Now:')} ${note.text}${expiry}` : t('No message yet.');
    find('#clear-note').hidden = !note;
    find('#online').textContent = `${t('Now')} ${duration(settings.online_minutes)}`;

    list('#projects', settings.projects, ({ name, folder }) => ({
        name,
        detail: folder,
        action: t('Make private'),
        change: { change: 'remove_project', folder },
    }));
    list('#apps', settings.apps, ({ id, name, is_editor }) => ({
        name,
        detail: is_editor ? 'editor' : '',
        action: t('Remove'),
        change: { change: 'remove_app', id },
    }));
    list('#hidden-apps', settings.hidden_apps, (name) => ({
        name,
        detail: '',
        action: t('Show again'),
        change: { change: 'unhide_app', name },
    }));

    find('#settings').hidden = false;
}

function list(selector, items, describe) {
    const rows = items.map((item) => {
        const { name, detail, action, change } = describe(item);
        const row = document.createElement('li');
        const label = document.createElement('span');
        const small = document.createElement('small');
        const button = document.createElement('button');

        small.textContent = detail;
        label.append(name, small);
        button.type = 'button';
        button.textContent = action;
        button.setAttribute('aria-label', `${action}: ${name}`);
        button.addEventListener('click', () => request(change));
        row.append(label, button);

        return row;
    });

    if (rows.length === 0) {
        const empty = document.createElement('li');
        empty.className = 'hint';
        empty.textContent = t('None yet.');
        rows.push(empty);
    }

    find(selector).replaceChildren(...rows);
}

function duration(minutes) {
    const rest = `${minutes % 60} ${t('min')}`;

    return minutes < 60 ? rest : `${Math.floor(minutes / 60)} ${t('hr')} ${rest}`;
}

function onSubmit(selector, describe, clears) {
    const form = find(selector);

    form.addEventListener('submit', async (event) => {
        event.preventDefault();
        const accepted = await request(describe(Object.fromEntries(new FormData(form))));
        if (accepted && clears) form.reset();
    });
}

onSubmit('#profile', ({ name, mascot }) => ({ change: 'profile', name, mascot }), false);
onSubmit('#note', ({ text, minutes }) => ({ change: 'note', text, minutes: minutes ? Number(minutes) : null }), true);
onSubmit('#project', ({ folder, name }) => ({ change: 'add_project', folder, name }), true);
onSubmit('#hide-app', ({ name }) => ({ change: 'hide_app', name }), true);

find('#language').addEventListener('change', (event) => request({ change: 'language', language: event.target.value }));

find('#clear-note').addEventListener('click', () => request({ change: 'clear_note' }));

for (const input of switches) {
    input.addEventListener('change', async () => {
        const accepted = await request({ change: input.dataset.change, on: input.checked });
        if (!accepted) input.checked = !input.checked;
    });
}

// Settings may have changed in the terminal meanwhile.
window.addEventListener('focus', () => request());

void request();
