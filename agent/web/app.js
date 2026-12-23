const codeKey = 'code';

// The code moves out of the address, so it isn't left in view or in a bookmark.
if (location.hash.length > 1) {
    sessionStorage.setItem(codeKey, location.hash.slice(1));
    history.replaceState(null, '', '/');
}

const find = (selector) => document.querySelector(selector);
const switches = [...document.querySelectorAll('[data-change]')];
let shownProfile = '';

function say(message, isProblem = false) {
    find('#message').textContent = message;
    find('#message').classList.toggle('problem', isProblem);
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
        if (answer.warning) say(`Tersimpan, tapi: ${answer.warning}`, true);
        else say(change ? 'Tersimpan dan terkirim.' : 'Cuma bisa dibuka dari laptop ini.');
        return true;
    } catch {
        say('Tidak terhubung. Jalankan `kairos web` lagi di terminal.', true);
        return false;
    }
}

function show(settings) {
    for (const input of switches) input.checked = settings[input.dataset.change];

    // Leaves a name alone that is still being typed while another setting changes.
    const profile = JSON.stringify(settings.profile);
    if (profile !== shownProfile) {
        shownProfile = profile;
        find('#profile').elements.name.value = settings.profile.name;
        find('#profile').elements.mascot.value = settings.profile.mascot;
    }

    const { note } = settings;
    const expiry = note?.minutes_left ? ` (hilang dalam ${duration(note.minutes_left)})` : '';
    find('#current-note').textContent = note ? `Sekarang: ${note.text}${expiry}` : 'Belum ada pesan.';
    find('#clear-note').hidden = !note;
    find('#online').textContent = `Sekarang ${duration(settings.online_minutes)}`;

    list('#projects', settings.projects, ({ name, folder }) => ({
        name,
        detail: folder,
        action: 'Jadikan privat',
        change: { change: 'remove_project', folder },
    }));
    list('#apps', settings.apps, ({ id, name, is_editor }) => ({
        name,
        detail: is_editor ? 'editor' : '',
        action: 'Hapus',
        change: { change: 'remove_app', id },
    }));
    list('#hidden-apps', settings.hidden_apps, (name) => ({
        name,
        detail: '',
        action: 'Tampilkan lagi',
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
        empty.textContent = 'Belum ada.';
        rows.push(empty);
    }

    find(selector).replaceChildren(...rows);
}

function duration(minutes) {
    return minutes < 60 ? `${minutes} menit` : `${Math.floor(minutes / 60)} jam ${minutes % 60} menit`;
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
