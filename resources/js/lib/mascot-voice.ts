import type { MascotKind } from '@/types/presence';

interface Note {
    /** Pitches in hertz, spread evenly over the note. */
    pitches: number[];
    seconds: number;
}

interface Voice {
    wave: OscillatorType;
    /** The frequency the sound is centred on, which gives each animal its colour. */
    tone: number;
    notes: Note[];
}

const voices: Record<MascotKind, Voice> = {
    cat: { wave: 'square', tone: 1400, notes: [{ pitches: [620, 980, 880, 520], seconds: 0.34 }] },
    fox: {
        wave: 'triangle',
        tone: 1600,
        notes: [
            { pitches: [760, 1500, 900], seconds: 0.09 },
            { pitches: [820, 1650, 880], seconds: 0.12 },
        ],
    },
    duck: {
        wave: 'sawtooth',
        tone: 1100,
        notes: [
            { pitches: [300, 340, 210], seconds: 0.13 },
            { pitches: [280, 310, 180], seconds: 0.16 },
        ],
    },
};

const volume = 0.12;
const gapSeconds = 0.05;

let context: AudioContext | undefined;
let playing: OscillatorNode[] = [];

/** Plays the mascot's sound, low and slow while it sleeps. Browsers allow this only after a click or key press. */
export function speak(kind: MascotKind, isAsleep: boolean) {
    context ??= new AudioContext();
    void context.resume();
    playing.forEach((oscillator) => oscillator.stop());
    playing = [];

    const { wave, tone, notes } = voices[kind];
    const pitch = (isAsleep ? 0.5 : 1) * (0.94 + Math.random() * 0.12);
    const pace = isAsleep ? 1.8 : 1;
    let start = context.currentTime + 0.01;

    for (const { pitches, seconds } of notes) {
        const length = seconds * pace;
        const oscillator = new OscillatorNode(context, { type: wave });
        const filter = new BiquadFilterNode(context, { type: 'bandpass', frequency: tone * pitch, Q: 0.8 });
        const gain = new GainNode(context, { gain: 0 });

        oscillator.frequency.setValueCurveAtTime(
            pitches.map((hertz) => hertz * pitch),
            start,
            length,
        );
        gain.gain.setValueCurveAtTime(
            [0, 1, 0.8, 0].map((level) => level * volume * (isAsleep ? 0.5 : 1)),
            start,
            length,
        );
        oscillator.connect(filter).connect(gain).connect(context.destination);
        oscillator.start(start);
        oscillator.stop(start + length);

        playing.push(oscillator);
        start += length + gapSeconds;
    }
}
