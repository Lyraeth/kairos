// Draws every mascot for use outside the page: an image for shared links into public/previews/,
// home screen icons into public/icons/,
// and the pixels of each pose, with and without a hat, for the badge into resources/mascots.json.
// Run `node scripts/mascot-images.mjs` after adding or changing a mascot.
import { mkdir, writeFile } from 'node:fs/promises';
import { crc32, deflateSync } from 'node:zlib';

import react from '@vitejs/plugin-react';
import { createElement } from 'react';
import { renderToStaticMarkup } from 'react-dom/server';
import { createServer } from 'vite';

const width = 1200;
const height = 630;
const previewPixel = 28;
// Small enough to fit the middle circle that every phone keeps visible.
const iconPixels = { 192: 7, 512: 18 };
const poses = ['idle', 'typing', 'music', 'away', 'sleeping'];

// The page's light colours, from resources/css/app.css.
const background = '#fafafa';
const card = '#ffffff';
const border = '#dedede';
const fills = {
    'fill-foreground': '#171717',
    'fill-card': card,
    'fill-muted-foreground': '#666666',
    'fill-primary': '#b8502f',
    'fill-gold': '#d99a00',
};

const vite = await createServer({
    configFile: false,
    plugins: [react()],
    server: { middlewareMode: true, ws: false, watch: null },
    appType: 'custom',
    logLevel: 'error',
});

try {
    const { Mascot, mascots, seasons } = await vite.ssrLoadModule('/resources/js/components/mascot.tsx');

    await mkdir('public/previews', { recursive: true });
    await mkdir('public/icons', { recursive: true });

    const render = (kind, pose, season) => renderToStaticMarkup(createElement(Mascot, { kind, pose, season }));
    const byName = (names, describe) => Object.fromEntries(names.map((name) => [name, describe(name)]));

    for (const kind of mascots) {
        const markup = render(kind, 'idle');

        await writeFile(`public/previews/${kind}.png`, preview(markup));
        for (const [size, pixel] of Object.entries(iconPixels)) {
            await writeFile(`public/icons/${kind}-${size}.png`, icon(markup, Number(size), pixel));
        }
    }

    const badges = byName(['plain', ...seasons], (season) =>
        byName(mascots, (kind) =>
            byName(poses, (pose) => pixelsOf(render(kind, pose, season === 'plain' ? null : season))),
        ),
    );

    await writeFile('resources/mascots.json', `${JSON.stringify(badges, null, 4)}\n`);
} finally {
    await vite.close();
}

/** The drawing without its <svg>, using the short class names of resources/views/badge.html. */
function pixelsOf(markup) {
    return markup
        .replace(/^<svg[^>]*>|<\/svg>$/g, '')
        .replaceAll(/<\/rect>/g, '')
        .replaceAll(/(<rect[^>]*?)\/?>/g, '$1/>')
        .replaceAll(/class="[^"]*animate-(frame-[ab])[^"]*"/g, 'class="$1"')
        .replaceAll(/class="fill-([a-z-]+)"/g, 'class="$1"');
}

function preview(markup) {
    const image = canvas(width, height, background);

    frame(image, 48, 48, width - 96, height - 96);
    drawMascot(image, markup, previewPixel, (width - 16 * previewPixel) / 2, (height - 13 * previewPixel) / 2);

    return png(image);
}

function icon(markup, size, pixel) {
    const image = canvas(size, size, card);

    // The drawing is 16 pixels wide and 15 high, and starts 2 above zero.
    drawMascot(image, markup, pixel, (size - 16 * pixel) / 2, Math.round((size - 11 * pixel) / 2));

    return png(image);
}

function canvas(width, height, colour) {
    const image = { width, height, data: Buffer.alloc(width * height * 3) };
    fill(image, 0, 0, width, height, colour);

    return image;
}

function drawMascot(image, markup, pixel, left, top) {
    // The second frame of the animation comes last, and the image needs only the first.
    const [firstFrame] = markup.split('<g class="motion-safe:animate-frame-b');
    const pixels = [...firstFrame.matchAll(/<rect x="(.+?)" y="(.+?)" width="(.+?)" height="(.+?)" class="(.+?)"/g)];

    for (const [, x, y, columns, rows, className] of pixels) {
        fill(image, left + x * pixel, top + y * pixel, columns * pixel, rows * pixel, fills[className]);
    }
}

function frame(image, x, y, columns, rows) {
    fill(image, x, y, columns, rows, border);
    fill(image, x + 2, y + 2, columns - 4, rows - 4, card);

    for (const cornerX of [x, x + columns - 2]) {
        for (const cornerY of [y, y + rows - 2]) {
            fill(image, cornerX - 8, cornerY - 8, 18, 18, border);
            fill(image, cornerX - 6, cornerY - 6, 14, 14, background);
        }
    }
}

function fill(image, x, y, columns, rows, colour) {
    const line = Buffer.alloc(columns * 3, Buffer.from(colour.slice(1), 'hex'));

    for (let row = y; row < y + rows; row++) {
        line.copy(image.data, (row * image.width + x) * 3);
    }
}

function png({ width, height, data }) {
    const lines = Array.from({ length: height }, (_, row) =>
        Buffer.concat([Buffer.of(0), data.subarray(row * width * 3, (row + 1) * width * 3)]),
    );
    const header = Buffer.alloc(13);
    header.writeUInt32BE(width, 0);
    header.writeUInt32BE(height, 4);
    header.set([8, 2], 8);

    return Buffer.concat([
        Buffer.from('\x89PNG\r\n\x1a\n', 'latin1'),
        chunk('IHDR', header),
        chunk('IDAT', deflateSync(Buffer.concat(lines), { level: 9 })),
        chunk('IEND', Buffer.alloc(0)),
    ]);
}

function chunk(type, data) {
    const body = Buffer.concat([Buffer.from(type, 'latin1'), data]);
    const length = Buffer.alloc(4);
    const checksum = Buffer.alloc(4);
    length.writeUInt32BE(data.length);
    checksum.writeUInt32BE(crc32(body));

    return Buffer.concat([length, body, checksum]);
}
