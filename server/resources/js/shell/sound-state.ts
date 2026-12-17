// The pure part of the sound of a device (okf/architecture/shell.md,
// „Sound“): three channels with their own switch and level, the codes of
// the actions, the numbers of the admin panel they take their strength
// from, and what is stored on the device. No React, no Web Audio: tested in
// scripts/sound.test.ts.

export type Channel = 'musik' | 'effekte' | 'oberflaeche';
export type Level = 'leise' | 'mittel' | 'laut';

export interface ChannelSetting {
    on: boolean;
    level: Level;
}

export type SoundState = Record<Channel, ChannelSetting>;

/** The numbers of the window `konto`, by code. */
export type SoundNumbers = Record<string, number>;

export interface Tone {
    hz: number;
    ms: number;
    gain: number;
}

export const CHANNELS: readonly Channel[] = ['musik', 'effekte', 'oberflaeche'];
export const LEVELS: readonly Level[] = ['leise', 'mittel', 'laut'];

/** The code of a channel in `data-a` of `data-n="ton"`. */
export const CODES: Record<Channel, string> = { musik: 'mus', effekte: 'sfx', oberflaeche: 'ui' };

/** The number of the base volume of each channel. */
export const BASE_CODES: Record<Channel, string> = {
    musik: 'sound.music_volume',
    effekte: 'sound.effects_volume',
    oberflaeche: 'sound.interface_volume',
};

/** The number of the strength of each level. */
export const LEVEL_CODES: Record<Level, string> = {
    leise: 'sound.volume_quiet',
    mittel: 'sound.volume_medium',
    laut: 'sound.volume_loud',
};

/** The numbers of the interface tone: pitch and length. */
export const TONE_CODES = { hz: 'sound.interface_hz', ms: 'sound.interface_ms' };

export const STORE_KEY = 'polis.ton';

/** The action that switches every channel off. */
const EVERY = 'all';

export function defaults(): SoundState {
    return {
        musik: { on: false, level: 'mittel' },
        effekte: { on: false, level: 'mittel' },
        oberflaeche: { on: false, level: 'mittel' },
    };
}

function isLevel(value: unknown): value is Level {
    return typeof value === 'string' && (LEVELS as readonly string[]).includes(value);
}

/** The stored settings (localStorage text), tolerant of anything. */
export function parse(text: string | null): SoundState {
    const state = defaults();
    let stored: unknown;
    try {
        stored = JSON.parse(text ?? 'null');
    } catch {
        return state;
    }
    if (typeof stored !== 'object' || stored === null) return state;
    for (const channel of CHANNELS) {
        const found = (stored as Record<string, unknown>)[channel];
        if (typeof found !== 'object' || found === null) continue;
        const { on, level } = found as Record<string, unknown>;
        if (typeof on === 'boolean') state[channel].on = on;
        if (isLevel(level)) state[channel].level = level;
    }
    return state;
}

/** Runs one `data-a` of `data-n="ton"`: `<code>:1|0`, `<code>:<level>`, `all:0`. */
function perform(state: SoundState, argument: string): SoundState {
    const [what, value] = argument.split(':');
    if (what === EVERY && value === '0') {
        const mute = defaults();
        for (const channel of CHANNELS) mute[channel] = { ...state[channel], on: false };
        return mute;
    }
    const channel = CHANNELS.find((found) => CODES[found] === what);
    if (!channel) return state;
    if (value === '1' || value === '0') return { ...state, [channel]: { ...state[channel], on: value === '1' } };
    if (isLevel(value)) return { ...state, [channel]: { ...state[channel], level: value } };
    return state;
}

/** The short name `act` is the one the tests and the shell know. */
export { perform as act };

/** The gain of a channel, 0 to 1; 0 while it is off or without numbers. */
export function gain(state: SoundState, channel: Channel, numbers: SoundNumbers): number {
    const setting = state[channel];
    const full = numbers[LEVEL_CODES.laut];
    const base = numbers[BASE_CODES[channel]];
    const level = numbers[LEVEL_CODES[setting.level]];
    if (!setting.on || !full || base === undefined || level === undefined) return 0;
    return (base / full) * (level / full);
}

/** The tone of a button press, or null while the interface is off. */
export function clickTone(state: SoundState, numbers: SoundNumbers): Tone | null {
    const pitch = numbers[TONE_CODES.hz];
    const span = numbers[TONE_CODES.ms];
    const loud = gain(state, 'oberflaeche', numbers);
    if (pitch === undefined || span === undefined || loud <= 0) return null;
    return { hz: pitch, ms: span, gain: loud };
}
