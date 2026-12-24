import { afterEach, beforeEach, expect, test, vi } from 'vite-plus/test';

import { texts } from '@/lib/text';
import type { MascotKind } from '@/types/presence';

const kinds = Object.keys(texts.en.mascotCries) as MascotKind[];

let oscillators: FakeNode[];
let gains: FakeNode[];
let speak: (kind: MascotKind, isAsleep: boolean) => void;

class FakeNode {
    frequency = { setValueCurveAtTime: vi.fn<(curve: number[], start: number, length: number) => void>() };
    gain = { setValueCurveAtTime: vi.fn<(curve: number[], start: number, length: number) => void>() };
    start = vi.fn<(time: number) => void>();
    stop = vi.fn<(time?: number) => void>();
    connect = (next: unknown) => next;
}

beforeEach(async () => {
    oscillators = [];
    gains = [];

    vi.stubGlobal(
        'AudioContext',
        class {
            currentTime = 0;
            destination = {};
            resume = () => Promise.resolve();
        },
    );
    vi.stubGlobal('BiquadFilterNode', FakeNode);
    vi.stubGlobal(
        'OscillatorNode',
        class extends FakeNode {
            constructor() {
                super();
                oscillators.push(this);
            }
        },
    );
    vi.stubGlobal(
        'GainNode',
        class extends FakeNode {
            constructor() {
                super();
                gains.push(this);
            }
        },
    );
    vi.spyOn(Math, 'random').mockReturnValue(0.5);

    // A fresh module, because it keeps the audio context and the playing notes.
    vi.resetModules();
    ({ speak } = await import('@/lib/mascot-voice'));
});

afterEach(() => {
    vi.unstubAllGlobals();
    vi.restoreAllMocks();
});

test.each(kinds)('the %s plays its notes one after another', (kind) => {
    speak(kind, false);

    expect(oscillators.length).toBeGreaterThan(0);
    oscillators.forEach((oscillator, index) => {
        const next = oscillators[index + 1];
        if (next) expect(next.start.mock.calls[0]![0]).toBeGreaterThan(oscillator.stop.mock.calls[0]![0]!);
    });
});

test('a sleeping mascot sounds lower, slower, and quieter', () => {
    speak('cat', false);
    speak('cat', true);

    const [awakePitches, , awakeLength] = oscillators[0]!.frequency.setValueCurveAtTime.mock.calls[0]!;
    const [asleepPitches, , asleepLength] = oscillators[1]!.frequency.setValueCurveAtTime.mock.calls[0]!;
    const loudest = (node: FakeNode) => Math.max(...node.gain.setValueCurveAtTime.mock.calls[0]![0]);

    expect(asleepPitches[0]).toBeCloseTo(awakePitches[0]! / 2);
    expect(asleepLength).toBeGreaterThan(awakeLength);
    expect(loudest(gains[1]!)).toBeLessThan(loudest(gains[0]!));
});

test('a new sound cuts off the previous one', () => {
    speak('cat', false);
    expect(oscillators[0]!.stop).toHaveBeenCalledTimes(1);

    speak('duck', false);
    expect(oscillators[0]!.stop).toHaveBeenCalledTimes(2);
    expect(oscillators[0]!.stop).toHaveBeenLastCalledWith();
});
