export type Pose = 'idle' | 'typing' | 'music' | 'away' | 'sleeping';

type Pixels = [x: number, y: number, width: number, height: number, className: string];

const ink = 'fill-foreground';
const gap = 'fill-card';
const soft = 'fill-muted-foreground';
const accent = 'fill-primary';

const head: Pixels[] = [
    [2, 0, 2, 1, ink],
    [12, 0, 2, 1, ink],
    [2, 1, 3, 1, ink],
    [11, 1, 3, 1, ink],
    [2, 2, 12, 5, ink],
    [3, 7, 10, 1, ink],
    [7, 6, 2, 1, gap],
];

const body: Pixels[] = [
    [4, 8, 8, 1, ink],
    [3, 9, 10, 3, ink],
    [3, 12, 2, 1, ink],
    [6, 12, 4, 1, ink],
    [11, 12, 2, 1, ink],
];

const openEyes: Pixels[] = [
    [4, 4, 1, 2, gap],
    [11, 4, 1, 2, gap],
];

const sideEyes: Pixels[] = [
    [5, 4, 1, 2, gap],
    [12, 4, 1, 2, gap],
];

const closedEyes: Pixels[] = [
    [4, 5, 2, 1, gap],
    [10, 5, 2, 1, gap],
];

const laptop: Pixels[] = [
    [3, 8, 10, 1, gap],
    [3, 9, 10, 4, soft],
    [7, 10, 2, 2, accent],
    [2, 13, 12, 1, soft],
];

const headphones: Pixels[] = [
    [5, 1, 6, 1, accent],
    [1, 3, 1, 3, accent],
    [14, 3, 1, 3, accent],
];

const mug: Pixels[] = [
    [14, 10, 3, 3, soft],
    [17, 11, 1, 1, soft],
];

const poses: Record<Pose, { base: Pixels[]; frames: [Pixels[], Pixels[]] }> = {
    idle: { base: [...head, ...body], frames: [openEyes, sideEyes] },
    typing: {
        base: [...head, ...body, ...openEyes, ...laptop],
        frames: [[[1, 11, 2, 2, ink]], [[13, 11, 2, 2, ink]]],
    },
    music: {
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
    },
    away: {
        base: [...head, ...body, ...closedEyes, ...mug],
        frames: [[[14, 8, 1, 1, soft]], [[16, 7, 1, 1, soft]]],
    },
    sleeping: {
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
    },
};

export function Mascot({ pose, className }: { pose: Pose; className?: string }) {
    const { base, frames } = poses[pose];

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
                <rect key={`${x},${y},${fill}`} x={x} y={y} width={width} height={height} className={fill} />
            ))}
        </g>
    );
}

function lowered([x, y, width, height, fill]: Pixels): Pixels {
    return [x, y + 5, width, height, fill];
}
