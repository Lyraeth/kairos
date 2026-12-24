import type { MascotKind, Season } from '@/types/presence';

export type Pose = 'idle' | 'typing' | 'music' | 'away' | 'sleeping';

type Pixels = [x: number, y: number, width: number, height: number, className: string];

const ink = 'fill-foreground';
const gap = 'fill-card';
const soft = 'fill-muted-foreground';
const accent = 'fill-primary';
const festive = 'fill-festive';
const gold = 'fill-gold';
const snow = 'fill-snow';

interface Shape {
    head: Pixels[];
    /** On top of the head, where a hat covers it. */
    crest?: Pixels[];
    body: Pixels[];
    openEyes: Pixels[];
    sideEyes: Pixels[];
    closedEyes: Pixels[];
    headphones: Pixels[];
}

const cat: Shape = {
    head: [
        [2, 0, 2, 1, ink],
        [12, 0, 2, 1, ink],
        [2, 1, 3, 1, ink],
        [11, 1, 3, 1, ink],
        [2, 2, 12, 5, ink],
        [3, 7, 10, 1, ink],
        [7, 6, 2, 1, gap],
    ],
    body: [
        [4, 8, 8, 1, ink],
        [3, 9, 10, 3, ink],
        [3, 12, 2, 1, ink],
        [6, 12, 4, 1, ink],
        [11, 12, 2, 1, ink],
    ],
    openEyes: [
        [4, 4, 1, 2, gap],
        [11, 4, 1, 2, gap],
    ],
    sideEyes: [
        [5, 4, 1, 2, gap],
        [12, 4, 1, 2, gap],
    ],
    closedEyes: [
        [4, 5, 2, 1, gap],
        [10, 5, 2, 1, gap],
    ],
    headphones: [
        [5, 1, 6, 1, accent],
        [1, 3, 1, 3, accent],
        [14, 3, 1, 3, accent],
    ],
};

const fox: Shape = {
    head: [
        [2, -1, 1, 1, ink],
        [13, -1, 1, 1, ink],
        [2, 0, 2, 1, accent],
        [12, 0, 2, 1, accent],
        [2, 1, 3, 1, accent],
        [11, 1, 3, 1, accent],
        [2, 2, 12, 3, accent],
        [1, 5, 14, 1, accent],
        [2, 6, 12, 1, accent],
        [4, 7, 8, 1, accent],
        [4, 6, 3, 1, gap],
        [9, 6, 3, 1, gap],
        [6, 7, 4, 1, gap],
        [7, 6, 2, 1, ink],
    ],
    body: [
        [0, 7, 2, 1, ink],
        [0, 8, 2, 2, accent],
        [1, 10, 2, 2, accent],
        [5, 8, 6, 1, accent],
        [3, 9, 10, 3, accent],
        [6, 9, 4, 2, gap],
        [3, 12, 3, 1, ink],
        [10, 12, 3, 1, ink],
    ],
    openEyes: [
        [4, 3, 1, 2, ink],
        [11, 3, 1, 2, ink],
    ],
    sideEyes: [
        [5, 3, 1, 2, ink],
        [12, 3, 1, 2, ink],
    ],
    closedEyes: [
        [4, 4, 2, 1, ink],
        [10, 4, 2, 1, ink],
    ],
    headphones: [
        [5, 1, 6, 1, ink],
        [1, 2, 1, 3, ink],
        [14, 2, 1, 3, ink],
    ],
};

const duck: Shape = {
    head: [
        [5, 1, 6, 1, ink],
        [4, 2, 8, 1, ink],
        [3, 3, 10, 4, ink],
        [4, 7, 8, 1, ink],
        [6, 5, 4, 1, accent],
        [5, 6, 6, 1, accent],
    ],
    crest: [
        [8, -1, 2, 1, ink],
        [7, 0, 2, 1, ink],
    ],
    body: [
        [5, 8, 6, 1, ink],
        [3, 9, 10, 2, ink],
        [2, 9, 1, 2, ink],
        [13, 9, 1, 2, ink],
        [4, 11, 8, 1, ink],
        [4, 12, 3, 1, accent],
        [9, 12, 3, 1, accent],
    ],
    openEyes: [
        [5, 3, 1, 2, gap],
        [10, 3, 1, 2, gap],
    ],
    sideEyes: [
        [6, 3, 1, 2, gap],
        [11, 3, 1, 2, gap],
    ],
    closedEyes: [
        [4, 4, 2, 1, gap],
        [10, 4, 2, 1, gap],
    ],
    headphones: [
        [5, 0, 6, 1, accent],
        [2, 3, 1, 3, accent],
        [13, 3, 1, 3, accent],
    ],
};

const owl: Shape = {
    head: [
        [2, -1, 2, 1, ink],
        [12, -1, 2, 1, ink],
        [2, 0, 4, 1, ink],
        [10, 0, 4, 1, ink],
        [2, 1, 12, 6, ink],
        [3, 7, 10, 1, ink],
        [4, 3, 3, 3, gap],
        [9, 3, 3, 3, gap],
        [7, 5, 2, 2, accent],
    ],
    body: [
        [3, 8, 10, 4, ink],
        [2, 8, 1, 3, ink],
        [13, 8, 1, 3, ink],
        [5, 9, 2, 1, soft],
        [9, 9, 2, 1, soft],
        [7, 10, 2, 1, soft],
        [5, 12, 2, 1, accent],
        [9, 12, 2, 1, accent],
    ],
    openEyes: [
        [5, 3, 1, 2, ink],
        [10, 3, 1, 2, ink],
    ],
    sideEyes: [
        [6, 3, 1, 2, ink],
        [11, 3, 1, 2, ink],
    ],
    closedEyes: [
        [4, 3, 3, 2, ink],
        [9, 3, 3, 2, ink],
    ],
    headphones: [
        [5, 0, 6, 1, accent],
        [1, 3, 1, 3, accent],
        [14, 3, 1, 3, accent],
    ],
};

const chicken: Shape = {
    head: [
        [5, 0, 6, 1, soft],
        [4, 1, 8, 1, soft],
        [3, 2, 10, 5, soft],
        [4, 7, 8, 1, soft],
        [7, 4, 2, 2, ink],
        [7, 6, 2, 2, accent],
    ],
    crest: [
        [6, -2, 1, 1, accent],
        [8, -2, 1, 1, accent],
        [6, -1, 5, 1, accent],
    ],
    body: [
        [1, 7, 1, 3, soft],
        [2, 8, 1, 3, soft],
        [4, 8, 8, 1, soft],
        [3, 9, 10, 2, soft],
        [4, 11, 8, 1, soft],
        [5, 12, 2, 1, accent],
        [9, 12, 2, 1, accent],
    ],
    openEyes: [
        [4, 3, 1, 2, ink],
        [11, 3, 1, 2, ink],
    ],
    sideEyes: [
        [5, 3, 1, 2, ink],
        [12, 3, 1, 2, ink],
    ],
    closedEyes: [
        [4, 4, 2, 1, ink],
        [10, 4, 2, 1, ink],
    ],
    headphones: [
        [5, 0, 6, 1, ink],
        [2, 3, 1, 3, ink],
        [13, 3, 1, 3, ink],
    ],
};

const cow: Shape = {
    head: [
        [3, -2, 1, 2, soft],
        [12, -2, 1, 2, soft],
        [3, 0, 10, 5, ink],
        [1, 1, 2, 2, ink],
        [13, 1, 2, 2, ink],
        [7, 0, 2, 4, gap],
        [3, 5, 10, 2, accent],
        [4, 7, 8, 1, accent],
        [5, 6, 1, 1, ink],
        [10, 6, 1, 1, ink],
    ],
    body: [
        [3, 8, 10, 4, ink],
        [4, 9, 3, 2, gap],
        [9, 10, 3, 2, gap],
        [3, 12, 3, 1, soft],
        [10, 12, 3, 1, soft],
    ],
    openEyes: [
        [4, 2, 1, 2, gap],
        [11, 2, 1, 2, gap],
    ],
    sideEyes: [
        [5, 2, 1, 2, gap],
        [12, 2, 1, 2, gap],
    ],
    closedEyes: [
        [4, 3, 2, 1, gap],
        [10, 3, 2, 1, gap],
    ],
    headphones: [
        [4, -1, 8, 1, accent],
        [1, 1, 2, 3, accent],
        [13, 1, 2, 3, accent],
    ],
};

const goat: Shape = {
    head: [
        [3, -2, 2, 1, ink],
        [11, -2, 2, 1, ink],
        [4, -1, 2, 1, ink],
        [10, -1, 2, 1, ink],
        [5, 0, 1, 1, ink],
        [10, 0, 1, 1, ink],
        [4, 1, 8, 5, soft],
        [5, 6, 6, 1, soft],
        [1, 2, 3, 1, soft],
        [12, 2, 3, 1, soft],
        [1, 3, 2, 1, soft],
        [13, 3, 2, 1, soft],
        [6, 5, 4, 2, gap],
        [7, 5, 2, 1, ink],
        [6, 7, 4, 1, ink],
    ],
    body: [
        [4, 8, 8, 1, soft],
        [3, 9, 10, 3, soft],
        [7, 8, 2, 1, ink],
        [3, 12, 2, 1, ink],
        [11, 12, 2, 1, ink],
    ],
    openEyes: [
        [5, 3, 1, 2, ink],
        [10, 3, 1, 2, ink],
    ],
    sideEyes: [
        [6, 3, 1, 2, ink],
        [11, 3, 1, 2, ink],
    ],
    closedEyes: [
        [5, 4, 2, 1, ink],
        [9, 4, 2, 1, ink],
    ],
    headphones: [
        [4, 1, 8, 1, accent],
        [3, 3, 1, 3, accent],
        [12, 3, 1, 3, accent],
    ],
};

const deer: Shape = {
    head: [
        [2, -2, 1, 1, ink],
        [4, -2, 1, 1, ink],
        [11, -2, 1, 1, ink],
        [13, -2, 1, 1, ink],
        [2, -1, 3, 1, ink],
        [11, -1, 3, 1, ink],
        [4, 0, 1, 1, ink],
        [11, 0, 1, 1, ink],
        [4, 1, 8, 5, accent],
        [5, 6, 6, 1, accent],
        [6, 7, 4, 1, accent],
        [1, 2, 3, 1, accent],
        [12, 2, 3, 1, accent],
        [2, 3, 2, 1, accent],
        [12, 3, 2, 1, accent],
        [6, 5, 4, 2, gap],
        [7, 5, 2, 1, ink],
    ],
    body: [
        [4, 8, 8, 1, accent],
        [3, 9, 10, 3, accent],
        [4, 9, 1, 1, gap],
        [6, 10, 1, 1, gap],
        [9, 9, 1, 1, gap],
        [11, 10, 1, 1, gap],
        [3, 12, 2, 1, ink],
        [11, 12, 2, 1, ink],
    ],
    openEyes: [
        [5, 3, 1, 2, ink],
        [10, 3, 1, 2, ink],
    ],
    sideEyes: [
        [6, 3, 1, 2, ink],
        [11, 3, 1, 2, ink],
    ],
    closedEyes: [
        [5, 4, 2, 1, ink],
        [9, 4, 2, 1, ink],
    ],
    headphones: [
        [5, 0, 6, 1, ink],
        [3, 3, 1, 3, ink],
        [12, 3, 1, 3, ink],
    ],
};

const monkey: Shape = {
    head: [
        [4, 0, 8, 1, ink],
        [3, 1, 10, 6, ink],
        [4, 7, 8, 1, ink],
        [1, 3, 2, 3, ink],
        [13, 3, 2, 3, ink],
        [4, 2, 3, 2, accent],
        [9, 2, 3, 2, accent],
        [4, 4, 8, 3, accent],
        [6, 5, 4, 1, ink],
    ],
    body: [
        [0, 7, 2, 1, ink],
        [0, 8, 1, 3, ink],
        [1, 11, 2, 1, ink],
        [4, 8, 8, 1, ink],
        [3, 9, 10, 3, ink],
        [6, 9, 4, 2, accent],
        [3, 12, 3, 1, accent],
        [10, 12, 3, 1, accent],
    ],
    openEyes: [
        [5, 3, 1, 2, ink],
        [10, 3, 1, 2, ink],
    ],
    sideEyes: [
        [6, 3, 1, 2, ink],
        [11, 3, 1, 2, ink],
    ],
    closedEyes: [
        [5, 4, 2, 1, ink],
        [9, 4, 2, 1, ink],
    ],
    headphones: [
        [5, -1, 6, 1, accent],
        [1, 3, 2, 3, accent],
        [13, 3, 2, 3, accent],
    ],
};

const capybara: Shape = {
    head: [
        [3, 0, 2, 1, ink],
        [11, 0, 2, 1, ink],
        [3, 1, 10, 1, accent],
        [2, 2, 12, 5, accent],
        [3, 7, 10, 1, accent],
        [5, 4, 6, 1, soft],
        [4, 5, 8, 3, soft],
        [6, 5, 4, 1, ink],
        [7, 7, 2, 1, ink],
    ],
    crest: [
        [8, -2, 2, 1, soft],
        [6, -1, 4, 2, gold],
    ],
    body: [
        [3, 8, 10, 1, accent],
        [2, 9, 12, 3, accent],
        [3, 12, 3, 1, ink],
        [10, 12, 3, 1, ink],
    ],
    openEyes: [
        [4, 2, 1, 2, ink],
        [11, 2, 1, 2, ink],
    ],
    sideEyes: [
        [5, 2, 1, 2, ink],
        [12, 2, 1, 2, ink],
    ],
    closedEyes: [
        [3, 3, 2, 1, ink],
        [11, 3, 2, 1, ink],
    ],
    headphones: [
        [5, 1, 6, 1, ink],
        [1, 3, 1, 3, ink],
        [14, 3, 1, 3, ink],
    ],
};

const shapes: Record<MascotKind, Shape> = { cat, fox, duck, owl, chicken, cow, goat, deer, monkey, capybara };

export const mascots = Object.keys(shapes) as MascotKind[];

// Every head has room for a hat between the ears or horns, just above the eyes.
const hats: Record<Season, Pixels[]> = {
    christmas: [
        [8, -2, 3, 1, festive],
        [6, -1, 5, 1, festive],
        [5, 0, 6, 1, festive],
        [11, -1, 1, 1, snow],
        [5, 1, 6, 1, snow],
    ],
    newyear: [
        [7, -2, 2, 1, festive],
        [6, -1, 4, 1, gold],
        [5, 0, 6, 1, festive],
        [5, 1, 6, 1, gold],
    ],
};

export const seasons = Object.keys(hats) as Season[];

const laptop: Pixels[] = [
    [3, 8, 10, 1, gap],
    [3, 9, 10, 4, soft],
    [7, 10, 2, 2, accent],
    [2, 13, 12, 1, soft],
];

const mug: Pixels[] = [
    [14, 10, 3, 3, soft],
    [17, 11, 1, 1, soft],
];

/** Puts the hat on, leaving out what would stick out from under it. */
function dressed(shape: Shape, season: Season | null): Shape {
    const { head, crest = [], headphones } = shape;
    if (!season) return { ...shape, head: [...crest, ...head] };

    const [, ...earCups] = headphones;
    return { ...shape, head: [...head, ...hats[season]], headphones: earCups };
}

function drawingFor(shape: Shape, pose: Pose): { base: Pixels[]; frames: [Pixels[], Pixels[]] } {
    const { head, body, openEyes, sideEyes, closedEyes, headphones } = shape;

    switch (pose) {
        case 'idle':
            return { base: [...head, ...body], frames: [openEyes, sideEyes] };
        case 'typing':
            return {
                base: [...head, ...body, ...openEyes, ...laptop],
                frames: [[[1, 11, 2, 2, ink]], [[13, 11, 2, 2, ink]]],
            };
        case 'music':
            return {
                base: [...head, ...body, ...closedEyes, ...headphones],
                frames: [
                    [
                        [16, 0, 1, 3, accent],
                        [15, 2, 1, 1, accent],
                    ],
                    [
                        [17, -2, 1, 3, accent],
                        [16, 0, 1, 1, accent],
                    ],
                ],
            };
        case 'away':
            return {
                base: [...head, ...body, ...closedEyes, ...mug],
                frames: [[[14, 8, 1, 1, soft]], [[16, 7, 1, 1, soft]]],
            };
        case 'sleeping':
            return {
                base: [...head.map(lowered), ...closedEyes.map(lowered), [1, 12, 14, 1, ink]],
                frames: [
                    [
                        [14, -1, 4, 1, soft],
                        [16, 0, 1, 1, soft],
                        [15, 1, 1, 1, soft],
                        [14, 2, 4, 1, soft],
                    ],
                    [[15, 2, 2, 1, soft]],
                ],
            };
    }
}

interface Props {
    kind: MascotKind;
    pose: Pose;
    season?: Season | null;
    isBlinking?: boolean;
    className?: string;
}

export function Mascot({ kind, pose, season = null, isBlinking = false, className }: Props) {
    const shape = dressed(shapes[kind], season);
    const { closedEyes } = shape;
    const { base, frames } = drawingFor(
        isBlinking ? { ...shape, openEyes: closedEyes, sideEyes: closedEyes } : shape,
        pose,
    );

    return (
        <svg viewBox="0 -2 18 16" shapeRendering="crispEdges" aria-hidden="true" className={className}>
            <PixelGroup pixels={base} />
            <PixelGroup pixels={frames[0]} className="motion-safe:animate-frame-a" />
            <PixelGroup pixels={frames[1]} className="motion-safe:animate-frame-b motion-reduce:hidden" />
        </svg>
    );
}

function PixelGroup({ pixels, className }: { pixels: Pixels[]; className?: string }) {
    return (
        <g className={className}>
            {pixels.map(([x, y, width, height, fill]) => (
                <rect
                    key={[x, y, width, height, fill].join()}
                    x={x}
                    y={y}
                    width={width}
                    height={height}
                    className={fill}
                />
            ))}
        </g>
    );
}

function lowered([x, y, width, height, fill]: Pixels): Pixels {
    return [x, y + 5, width, height, fill];
}
