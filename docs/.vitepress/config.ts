import { defineConfig } from 'vitepress';

// GitHub Pages serves the site under the repository's name; a domain of its own would need '/'.
const base = process.env.DOCS_BASE ?? '/kairos/';

const colour = (name: string) => `var(--kairos-${name})`;

export default defineConfig({
    base,
    lang: 'en',
    title: 'Kairos',
    description: 'A self-hosted page that shows what you are doing right now, with a pixel mascot',
    cleanUrls: true,
    ignoreDeadLinks: 'localhostLinks',
    head: [['link', { rel: 'icon', type: 'image/svg+xml', href: `${base}favicon.svg` }]],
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
            {
                text: 'Together',
                items: [{ text: 'Rooms', link: '/rooms' }],
            },
            {
                text: 'Reference',
                items: [
                    { text: 'Commands', link: '/commands' },
                    { text: 'Privacy', link: '/privacy' },
                ],
            },
        ],
        outline: { level: [2, 3], label: 'On this page' },
        search: { provider: 'local' },
        socialLinks: [{ icon: 'github', link: 'https://github.com/Lyraeth/kairos' }],
        editLink: { pattern: 'https://github.com/Lyraeth/kairos/edit/main/docs/:path', text: 'Edit this page' },
    },
});
