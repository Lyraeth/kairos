import { readFileSync } from 'node:fs';

type Poses = Record<'idle' | 'typing', string>;

export declare const data: Record<string, Poses>;

const drawings = new URL('../../../resources/mascots.json', import.meta.url);

/** Only the poses the front page draws, out of every pose and hat the server uses. */
export default {
    load(): Record<string, Poses> {
        const { plain } = JSON.parse(readFileSync(drawings, 'utf8')) as { plain: Record<string, Poses> };

        return Object.fromEntries(Object.entries(plain).map(([name, { idle, typing }]) => [name, { idle, typing }]));
    },
};
