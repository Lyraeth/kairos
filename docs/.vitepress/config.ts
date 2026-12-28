import { type DefaultTheme, defineConfig } from 'vitepress';

// GitHub Pages serves the site under the repository's name; a domain of its own would need '/'.
const base = process.env.DOCS_BASE ?? '/kairos/';

const colour = (name: string) => `var(--kairos-${name})`;

const editPattern = 'https://github.com/Lyraeth/kairos/edit/main/docs/:path';

const english: DefaultTheme.Config = {
    nav: [
        { text: 'Docs', link: '/install', activeMatch: '^/(install|integrations|server|rooms|commands|privacy)' },
        { text: 'Releases', link: 'https://github.com/Lyraeth/kairos/releases' },
    ],
    sidebar: [
        {
            text: 'Your page',
            items: [
                { text: 'Install', link: '/install' },
                { text: 'Integrations', link: '/integrations' },
                { text: 'Running the server', link: '/server' },
            ],
        },
        { text: 'Together', items: [{ text: 'Rooms', link: '/rooms' }] },
        {
            text: 'Reference',
            items: [
                { text: 'Commands', link: '/commands' },
                { text: 'Privacy', link: '/privacy' },
            ],
        },
    ],
    outline: { level: [2, 3], label: 'On this page' },
    editLink: { pattern: editPattern, text: 'Edit this page' },
};

const indonesian: DefaultTheme.Config = {
    nav: [
        { text: 'Panduan', link: '/id/install', activeMatch: '^/id/.' },
        { text: 'Rilis', link: 'https://github.com/Lyraeth/kairos/releases' },
    ],
    sidebar: [
        {
            text: 'Halamanmu',
            items: [
                { text: 'Pasang Kairos', link: '/id/install' },
                { text: 'Integrasi', link: '/id/integrations' },
                { text: 'Menjalankan server', link: '/id/server' },
            ],
        },
        { text: 'Bareng teman', items: [{ text: 'Room', link: '/id/rooms' }] },
        {
            text: 'Referensi',
            items: [
                { text: 'Perintah', link: '/id/commands' },
                { text: 'Privasi', link: '/id/privacy' },
            ],
        },
    ],
    outline: { level: [2, 3], label: 'Di halaman ini' },
    editLink: { pattern: editPattern, text: 'Edit halaman ini' },
    docFooter: { prev: 'Halaman sebelumnya', next: 'Halaman berikutnya' },
    langMenuLabel: 'Ganti bahasa',
    sidebarMenuLabel: 'Menu',
    returnToTopLabel: 'Kembali ke atas',
    skipToContentLabel: 'Langsung ke isi',
    darkModeSwitchLabel: 'Tampilan',
    lightModeSwitchTitle: 'Pakai mode terang',
    darkModeSwitchTitle: 'Pakai mode gelap',
};

export default defineConfig({
    base,
    title: 'Kairos',
    description: 'A self-hosted page that shows what you are doing right now, with a pixel mascot',
    cleanUrls: true,
    ignoreDeadLinks: 'localhostLinks',
    head: [['link', { rel: 'icon', type: 'image/svg+xml', href: `${base}favicon.svg` }]],
    locales: {
        root: { label: 'English', lang: 'en', themeConfig: english },
        id: { label: 'Bahasa Indonesia', lang: 'id', themeConfig: indonesian },
    },
    markdown: {
        // One theme for light and dark, since the colours themselves change.
        theme: {
            name: 'kairos',
            type: 'light',
            fg: colour('foreground'),
            bg: colour('card'),
            settings: [
                { settings: { foreground: colour('foreground') } },
                { scope: ['comment', 'punctuation.definition.comment'], settings: { foreground: colour('muted') } },
                { scope: ['string.quoted'], settings: { foreground: colour('primary') } },
            ],
        },
    },
    themeConfig: {
        logo: '/favicon.svg',
        socialLinks: [{ icon: 'github', link: 'https://github.com/Lyraeth/kairos' }],
        search: {
            provider: 'local',
            options: {
                locales: {
                    id: {
                        translations: {
                            button: { buttonText: 'Cari', buttonAriaLabel: 'Cari' },
                            modal: {
                                displayDetails: 'Tampilkan detail',
                                resetButtonTitle: 'Hapus pencarian',
                                backButtonTitle: 'Tutup pencarian',
                                noResultsText: 'Belum ada hasil untuk',
                                footer: {
                                    selectText: 'untuk membuka',
                                    navigateText: 'untuk pindah',
                                    closeText: 'untuk menutup',
                                },
                            },
                        },
                    },
                },
            },
        },
    },
});
