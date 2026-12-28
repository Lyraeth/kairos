interface HomeText {
    tagline: string;
    start: string;
    greet: string;
    guidesLabel: string;
    chooseMascot: string;
    license: string;
    feedback: string;
    guides: { goal: string; title: string; detail: string; link: string }[];
    facts: { label: string; text: string }[];
    lines: string[];
}

const en: HomeText = {
    tagline: 'A small public page that shows what you are doing right now. You host it yourself.',
    start: 'Get started',
    greet: 'Greet the mascot',
    guidesLabel: 'Guides',
    chooseMascot: 'Choose a mascot',
    license: 'MIT license',
    feedback: 'feedback',
    guides: [
        {
            goal: 'Your own page',
            title: 'Install it on Linux',
            detail: 'A server and an agent, on one computer',
            link: '/install',
        },
        {
            goal: "A friend's room",
            title: 'Join from Windows or Linux',
            detail: 'Only the agent, and an invite code',
            link: '/rooms#join-a-room',
        },
        {
            goal: 'A room for others',
            title: 'Host it on your server',
            detail: 'One page that only its members can open',
            link: '/rooms#host-a-room',
        },
    ],
    facts: [
        { label: 'Shows', text: 'Your project, Claude Code or Codex, music, and the focused app' },
        { label: 'Never sends', text: 'File names, window titles, or prompts' },
        { label: 'Private', text: 'Every project and app, until you allow its name' },
        { label: 'Keeps', text: 'Only what is going on now, never a history' },
    ],
    lines: ['click me if you dare', 'read the docs, I wrote none', 'one more bug, promise', 'it works on my laptop'],
};

const id: HomeText = {
    tagline: 'Halaman kecil yang menunjukkan kamu lagi apa sekarang. Jalan di servermu sendiri.',
    start: 'Mulai pasang',
    greet: 'Sapa mascot',
    guidesLabel: 'Panduan',
    chooseMascot: 'Pilih mascot',
    license: 'Lisensi MIT',
    feedback: 'masukan',
    guides: [
        {
            goal: 'Halaman sendiri',
            title: 'Pasang di Linux',
            detail: 'Server dan agent, di satu komputer',
            link: '/id/install',
        },
        {
            goal: 'Room teman',
            title: 'Gabung dari Windows atau Linux',
            detail: 'Cukup agent dan kode undangan',
            link: '/id/rooms#join-a-room',
        },
        {
            goal: 'Room bersama',
            title: 'Buat di servermu',
            detail: 'Hanya anggotanya yang bisa membuka',
            link: '/id/rooms#host-a-room',
        },
    ],
    facts: [
        { label: 'Tampil', text: 'Project, Claude Code atau Codex, musik, dan aplikasi yang kamu buka' },
        { label: 'Tidak dikirim', text: 'Nama file, judul jendela, dan prompt' },
        { label: 'Privat', text: 'Nama project dan aplikasi, sampai kamu izinkan' },
        { label: 'Disimpan', text: 'Hanya status saat ini, tanpa riwayat' },
    ],
    lines: [
        'klik gua kalau berani',
        'baca docs-nya, bukan gua yang nulis',
        'satu bug lagi, janji',
        'di laptop gua jalan kok',
    ],
};

export const homeText: Record<string, HomeText> = { en, id };
