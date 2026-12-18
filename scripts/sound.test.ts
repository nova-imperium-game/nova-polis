// The sound of a device per channel, written first (Kat/S-15, issue #218;
// ideas §10, issue #496):
//   * three channels, Musik, Effekte and Oberfläche, each with its own
//     switch and its own level (leise, mittel, laut);
//   * every channel is off until the player switches it on; „Alles stumm“
//     switches all three off;
//   * the base volume of each channel and the strength of each level are
//     numbers of the admin panel (`sound.*` in params.toml);
//   * the interface plays a short tone, made in the device (Web Audio), on
//     a button press, only while its channel is on;
//   * the settings stay on the device (localStorage).
//
// The pure part lives in server/resources/js/shell/sound-state.ts (no React,
// no Web Audio), imported directly (node strips the types); the module does
// not exist yet, so every test that needs it fails there first.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';

type Channel = 'musik' | 'effekte' | 'oberflaeche';
type Level = 'leise' | 'mittel' | 'laut';
interface ChannelSetting {
  on: boolean;
  level: Level;
}
type SoundState = Record<Channel, ChannelSetting>;
interface Tone {
  hz: number;
  ms: number;
  gain: number;
}
interface SoundModule {
  CHANNELS: readonly Channel[];
  /** The code of a channel in `data-a` of `data-n="ton"`. */
  CODES: Record<Channel, string>;
  /** The number of the base volume of each channel. */
  BASE_CODES: Record<Channel, string>;
  /** The number of the strength of each level. */
  LEVEL_CODES: Record<Level, string>;
  /** The numbers of the interface tone: pitch and length. */
  TONE_CODES: { hz: string; ms: string };
  STORE_KEY: string;
  defaults: () => SoundState;
  /** The stored settings (localStorage text), tolerant of anything. */
  parse: (text: string | null) => SoundState;
  /** Runs one `data-a` of `data-n="ton"`. */
  perform: (state: SoundState, argument: string) => SoundState;
  /** The gain of a channel, 0 to 1; 0 while it is off. */
  gain: (
    state: SoundState,
    channel: Channel,
    numbers: Record<string, number>,
  ) => number;
  /** The tone of a button press, or null while the interface is off. */
  clickTone: (
    state: SoundState,
    numbers: Record<string, number>,
  ) => Tone | null;
}

const MODULE = '../server/resources/js/shell/sound-state.ts';
const ROOT = new URL('..', import.meta.url);
const read = (file: string): string =>
  readFileSync(new URL(file, ROOT), 'utf8');

async function sound(): Promise<SoundModule> {
  return (await import(MODULE)) as SoundModule;
}

const CHANNELS: Channel[] = ['musik', 'effekte', 'oberflaeche'];
const LEVELS: Level[] = ['leise', 'mittel', 'laut'];
/** A click is short: at most this long. */
const SHORT_MS = 200;

/** The `[sound.*]` sections of params/sound.toml: code → default. */
function soundDefaults(): Record<string, number> {
  const values: Record<string, number> = {};
  let section: string | null = null;
  for (const line of read('crates/polis-config/params/sound.toml').split(
    '\n',
  )) {
    const head = /^\[([^\]]+)\]/.exec(line);
    if (head) {
      section = head[1]!.startsWith('sound.') ? head[1]! : null;
      continue;
    }
    const value = /^default\s*=\s*(-?[\d_.]+)/.exec(line);
    if (section && value) values[section] = Number(value[1]!.replace(/_/g, ''));
  }
  return values;
}

test('Drei Kanäle mit eigenem Schalter und eigener Stufe, alle aus', async () => {
  const module = await sound();
  assert.deepEqual([...module.CHANNELS], CHANNELS);
  const fresh = module.defaults();
  for (const channel of CHANNELS) {
    assert.equal(fresh[channel].on, false, `${channel} ist aus`);
    assert.ok(LEVELS.includes(fresh[channel].level), channel);
  }
  assert.deepEqual(module.parse(null), fresh, 'ein neues Gerät: alles aus');
  assert.deepEqual(module.parse('kein json'), fresh);
  assert.deepEqual(module.parse('{"musik":{"on":"ja"}}'), fresh);
  const codes = new Set(Object.values(module.CODES));
  assert.equal(codes.size, CHANNELS.length, 'ein Code je Kanal');
});

test('Ein Kanal schaltet und stellt seine Stufe, ohne die anderen', async () => {
  const module = await sound();
  let state = module.defaults();
  state = module.perform(state, `${module.CODES.oberflaeche}:1`);
  assert.equal(state.oberflaeche.on, true);
  assert.equal(state.musik.on, false);
  assert.equal(state.effekte.on, false);
  state = module.perform(state, `${module.CODES.effekte}:leise`);
  assert.equal(state.effekte.level, 'leise');
  assert.equal(state.effekte.on, false, 'die Stufe schaltet nicht ein');
  const fresh = module.defaults();
  assert.equal(state.musik.level, fresh.musik.level, 'nur ihr Kanal');
  assert.equal(state.oberflaeche.level, fresh.oberflaeche.level);
  state = module.perform(state, `${module.CODES.effekte}:1`);
  state = module.perform(state, `${module.CODES.oberflaeche}:laut`);
  const kept = module.parse(JSON.stringify(state));
  assert.deepEqual(kept, state, 'gespeichert und wieder gelesen');
  assert.deepEqual(
    module.perform(state, `${module.CODES.musik}:zu-laut`),
    state,
    'eine unbekannte Stufe ändert nichts',
  );
  assert.deepEqual(module.perform(state, 'xyz:1'), state);
  const mute = module.perform(state, 'all:0');
  for (const channel of CHANNELS)
    assert.equal(mute[channel].on, false, `Alles stumm: ${channel}`);
  assert.equal(mute.effekte.level, 'leise', 'stumm vergisst die Stufen nicht');
});

test('Grundlautstärke je Kanal und Stärke je Stufe sind Admin-Zahlen', async () => {
  const module = await sound();
  const numbers = soundDefaults();
  const used = [
    ...Object.values(module.BASE_CODES),
    ...Object.values(module.LEVEL_CODES),
    module.TONE_CODES.hz,
    module.TONE_CODES.ms,
  ];
  for (const code of used)
    assert.ok(code in numbers, `${code} steht in params.toml`);
  assert.equal(new Set(Object.values(module.BASE_CODES)).size, 3);
  let state = module.defaults();
  for (const channel of CHANNELS)
    assert.equal(module.gain(state, channel, numbers), 0, `${channel} aus`);
  state = module.perform(state, `${module.CODES.effekte}:1`);
  const full = numbers[module.LEVEL_CODES.laut]!;
  for (const level of LEVELS) {
    state = module.perform(state, `${module.CODES.effekte}:${level}`);
    const expected =
      (numbers[module.BASE_CODES.effekte]! / full) *
      (numbers[module.LEVEL_CODES[level]]! / full);
    assert.ok(
      Math.abs(module.gain(state, 'effekte', numbers) - expected) < 1e-9,
      `Effekte ${level}`,
    );
  }
  assert.ok(
    module.gain(
      module.perform(state, `${module.CODES.effekte}:leise`),
      'effekte',
      numbers,
    ) <
      module.gain(
        module.perform(state, `${module.CODES.effekte}:laut`),
        'effekte',
        numbers,
      ),
    'leise ist leiser als laut',
  );
  assert.equal(module.gain(state, 'effekte', {}), 0, 'ohne Zahlen kein Ton');
});

test('Die Oberfläche klickt kurz, nur wenn ihr Kanal an ist', async () => {
  const module = await sound();
  const numbers = soundDefaults();
  let state = module.defaults();
  assert.equal(module.clickTone(state, numbers), null, 'aus: kein Klick');
  state = module.perform(state, `${module.CODES.oberflaeche}:1`);
  const tone = module.clickTone(state, numbers);
  assert.ok(tone, 'an: ein Klick');
  assert.equal(tone.hz, numbers[module.TONE_CODES.hz]);
  assert.equal(tone.ms, numbers[module.TONE_CODES.ms]);
  assert.ok(tone.ms > 0 && tone.ms <= SHORT_MS, `kurz: ${tone.ms} ms`);
  assert.equal(tone.gain, module.gain(state, 'oberflaeche', numbers));
  assert.ok(tone.gain > 0);
});

test('Jedes Gerät merkt sich seine Einstellung unter seinem Schlüssel', async () => {
  const module = await sound();
  assert.equal(module.STORE_KEY, 'polis.ton');
  const shell = read('server/resources/js/shell/sound.ts');
  assert.match(shell, /sound-state/, 'sound.ts baut auf dem reinen Modul auf');
  assert.match(shell, /createOscillator/, 'der Klick entsteht im Gerät');
});
