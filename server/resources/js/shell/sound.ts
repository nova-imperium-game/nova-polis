// The sound of this device (okf/architecture/shell.md, „Sound“): music made
// in the device and the switch for effects, kept per device in
// localStorage. The levels come from the admin panel (`sound.*`).
import { useSyncExternalStore } from 'react';

export type Level = 'leise' | 'mittel' | 'laut';

export interface SoundSettings {
    music: boolean;
    effects: boolean;
    level: Level;
}

/** The numbers of the window `konto`, by code. */
export type SoundNumbers = Record<string, number>;

const STORE_KEY = 'polis.ton';
const DEFAULTS: SoundSettings = { music: false, effects: true, level: 'mittel' };
const LEVEL_CODES: Record<Level, string> = {
    leise: 'sound.volume_quiet',
    mittel: 'sound.volume_medium',
    laut: 'sound.volume_loud',
};

let current: SoundSettings = read();
let numbers: SoundNumbers = {};
const listeners = new Set<() => void>();
let audio: { context: AudioContext; gain: GainNode } | null = null;

function read(): SoundSettings {
    if (typeof localStorage === 'undefined') return DEFAULTS;
    try {
        return { ...DEFAULTS, ...(JSON.parse(localStorage.getItem(STORE_KEY) ?? '{}') as Partial<SoundSettings>) };
    } catch {
        return DEFAULTS;
    }
}

/** The share of full strength for the level, or 0 without numbers. */
export function levelGain(level: Level, known: SoundNumbers): number {
    const full = known['sound.volume_loud'];
    const value = known[LEVEL_CODES[level]];
    return full && value !== undefined ? value / full : 0;
}

function musicGain(): number {
    const full = numbers['sound.volume_loud'];
    const base = numbers['sound.music_volume'];
    return full && base !== undefined ? (base / full) * levelGain(current.level, numbers) : 0;
}

function stopMusic() {
    if (!audio) return;
    void audio.context.close();
    audio = null;
}

function startMusic() {
    if (audio || typeof AudioContext === 'undefined') return;
    const context = new AudioContext();
    const gain = context.createGain();
    gain.gain.value = musicGain();
    gain.connect(context.destination);
    for (const code of ['sound.music_root_hz', 'sound.music_fifth_hz']) {
        const tone = context.createOscillator();
        tone.type = 'sine';
        tone.frequency.value = numbers[code] ?? 0;
        tone.connect(gain);
        tone.start();
    }
    audio = { context, gain };
}

function apply() {
    if (current.music && Object.keys(numbers).length > 0) startMusic();
    else stopMusic();
    if (audio) audio.gain.gain.value = musicGain();
}

function change(next: Partial<SoundSettings>) {
    current = { ...current, ...next };
    localStorage.setItem(STORE_KEY, JSON.stringify(current));
    apply();
    listeners.forEach((listener) => listener());
}

/** Takes the levels of the admin panel. */
export function useNumbers(known: SoundNumbers) {
    numbers = known;
}

/** Runs `data-n="ton"`: `mus:1|0`, `sfx:1|0`, `vol:leise|mittel|laut`, `all:0`. */
export function soundAction(argument: string) {
    const [what, value] = argument.split(':');
    if (what === 'mus') change({ music: value === '1' });
    else if (what === 'sfx') change({ effects: value === '1' });
    else if (what === 'vol' && (value === 'leise' || value === 'mittel' || value === 'laut')) change({ level: value });
    else if (what === 'all') change({ music: false, effects: false });
}

/** Whether effects may sound, and how loud (for the battle view). */
export function effectsGain(): number {
    return current.effects ? levelGain(current.level, numbers) : 0;
}

function subscribe(listener: () => void) {
    listeners.add(listener);
    return () => listeners.delete(listener);
}

/** The settings of this device, re-rendering on change. */
export function useSound(): SoundSettings {
    return useSyncExternalStore(
        subscribe,
        () => current,
        () => DEFAULTS,
    );
}
