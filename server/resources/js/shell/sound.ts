// The sound of this device (okf/architecture/shell.md, „Sound“): music made
// in the device, the effects of the battle and a click of the interface,
// each a channel with its own switch and level, kept per device in
// localStorage. The strength comes from the admin panel (`sound.*`); the
// pure part is in ./sound-state.ts.
import { useSyncExternalStore } from 'react';
import {
    STORE_KEY,
    clickTone,
    defaults,
    gain,
    parse,
    perform,
    type SoundNumbers,
    type SoundState,
} from './sound-state';

export type { Channel, Level, SoundNumbers, SoundState } from './sound-state';

const DEFAULTS = defaults();

let current: SoundState = read();
let numbers: SoundNumbers = {};
let asked = false;
const listeners = new Set<() => void>();
let music: { context: AudioContext; gain: GainNode } | null = null;
let clicker: AudioContext | null = null;

function read(): SoundState {
    if (typeof localStorage === 'undefined') return DEFAULTS;
    return parse(localStorage.getItem(STORE_KEY));
}

function stopMusic() {
    if (!music) return;
    void music.context.close();
    music = null;
}

function startMusic() {
    if (music || typeof AudioContext === 'undefined') return;
    const context = new AudioContext();
    const level = context.createGain();
    level.gain.value = gain(current, 'musik', numbers);
    level.connect(context.destination);
    for (const code of ['sound.music_root_hz', 'sound.music_fifth_hz']) {
        const tone = context.createOscillator();
        tone.type = 'sine';
        tone.frequency.value = numbers[code] ?? 0;
        tone.connect(level);
        tone.start();
    }
    music = { context, gain: level };
}

function apply() {
    if (current.musik.on && Object.keys(numbers).length > 0) startMusic();
    else stopMusic();
    if (music) music.gain.gain.value = gain(current, 'musik', numbers);
}

function notify() {
    listeners.forEach((listener) => listener());
}

/** Takes the numbers of the admin panel. */
export function useNumbers(known: SoundNumbers) {
    numbers = known;
    asked = true;
}

/** Runs `data-n="ton"`: `<code>:1|0`, `<code>:leise|mittel|laut`, `all:0`. */
export function soundAction(argument: string) {
    current = perform(current, argument);
    localStorage.setItem(STORE_KEY, JSON.stringify(current));
    apply();
    notify();
}

/**
 * The numbers come with the window `konto`; a device that never opened it
 * asks once per page load. A failed request stays silent and is not
 * repeated on every click: the numbers come when the window opens.
 */
function learn() {
    if (asked || typeof fetch === 'undefined') return;
    asked = true;
    fetch('/fenster/konto', { headers: { Accept: 'application/json' } })
        .then(async (response) => {
            if (!response.ok) return;
            const view = (await response.json()) as { numbers?: SoundNumbers };
            if (view.numbers) numbers = view.numbers;
            apply();
        })
        .catch(() => undefined);
}

/** Whether effects may sound, and how loud (for the battle view). */
export function effectsGain(): number {
    return gain(current, 'effekte', numbers);
}

/** The short click of a button press, while the channel „Oberfläche“ is on. */
export function pressClick() {
    if (!current.oberflaeche.on || typeof AudioContext === 'undefined') return;
    const tone = clickTone(current, numbers);
    if (!tone) {
        learn();
        return;
    }
    clicker ??= new AudioContext();
    void clicker.resume();
    const oscillator = clicker.createOscillator();
    const level = clicker.createGain();
    oscillator.frequency.value = tone.hz;
    level.gain.value = tone.gain;
    oscillator.connect(level);
    level.connect(clicker.destination);
    oscillator.onended = () => {
        oscillator.disconnect();
        level.disconnect();
    };
    oscillator.start();
    setTimeout(() => oscillator.stop(), tone.ms);
}

function subscribe(listener: () => void) {
    listeners.add(listener);
    return () => listeners.delete(listener);
}

/** The settings of this device, re-rendering on change. */
export function useSound(): SoundState {
    return useSyncExternalStore(
        subscribe,
        () => current,
        () => DEFAULTS,
    );
}
