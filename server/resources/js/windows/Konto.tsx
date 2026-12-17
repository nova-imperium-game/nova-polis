// The window „Einstellungen und Konto“ (`konto`): the sound of this device,
// the second factor and logging out (issue #169).
import { router, usePage } from '@inertiajs/react';
import { useEffect, useState } from 'react';
import type { MenuState } from '../shell/stages';
import { useNumbers, useSound, type Level, type SoundNumbers } from '../shell/sound';
import type { WindowDef } from './types';

const LEVELS: [Level, string][] = [
    ['leise', 'Leise'],
    ['mittel', 'Mittel'],
    ['laut', 'Laut'],
];

function Switch({ code, value }: { code: string; value: boolean }) {
    return (
        <div className="flex gap-2">
            <button type="button" className="btn-small" data-n="ton" data-a={`${code}:1`} aria-pressed={value}>
                An
            </button>
            <button type="button" className="btn-small" data-n="ton" data-a={`${code}:0`} aria-pressed={!value}>
                Aus
            </button>
        </div>
    );
}

function SettingRow({ title, hint, children }: { title: string; hint: string; children: React.ReactNode }) {
    return (
        <div className="flex flex-wrap items-center justify-between gap-2 border-b border-[#c9a227]/20 py-2">
            <div>
                <b>{title}</b>
                <p className="text-sm opacity-80">{hint}</p>
            </div>
            {children}
        </div>
    );
}

function Sound({ numbers }: { numbers: SoundNumbers }) {
    useNumbers(numbers);
    const sound = useSound();
    return (
        <div>
            <h3 className="text-sm tracking-wide">TON</h3>
            <SettingRow title="Musik" hint="Leise Hintergrundmusik, im Gerät erzeugt.">
                <Switch code="mus" value={sound.music} />
            </SettingRow>
            <SettingRow title="Soundeffekte" hint="Geschütze, Einschläge und Schilde in der Schlacht.">
                <Switch code="sfx" value={sound.effects} />
            </SettingRow>
            <SettingRow title="Lautstärke" hint="Gilt für Musik und Effekte.">
                <div className="flex gap-2">
                    {LEVELS.map(([level, title]) => (
                        <button
                            key={level}
                            type="button"
                            className="btn-small"
                            data-n="ton"
                            data-a={`vol:${level}`}
                            aria-pressed={sound.level === level}
                        >
                            {title}
                        </button>
                    ))}
                </div>
            </SettingRow>
            <button type="button" className="btn-small mt-3" data-n="ton" data-a="all:0">
                Alles stumm schalten
            </button>
            <p className="mt-2 text-sm">Jedes Gerät merkt sich seine eigene Einstellung.</p>
        </div>
    );
}

function Account() {
    return (
        <div className="mt-4">
            <h3 className="text-sm tracking-wide">KONTO</h3>
            <SettingRow
                title="Zweiter Faktor"
                hint="Eine Authenticator-App schützt dein Konto zusätzlich zum Passwort."
            >
                <a href="/konto/zweiter-faktor" className="btn-small">
                    Verwalten
                </a>
            </SettingRow>
            <button type="button" className="btn-small mt-3" onClick={() => router.post('/abmelden')}>
                Abmelden
            </button>
        </div>
    );
}

/** „Alles zeigen“: every window of the menu, greyed out below its stage. */
function ShowAll() {
    const menu = (usePage().props as { menu?: MenuState | null }).menu;
    const [on, setOn] = useState(menu?.show_all ?? false);
    useEffect(() => setOn(menu?.show_all ?? false), [menu?.show_all]);
    if (!menu) return null;
    return (
        <div>
            <h3 className="text-sm tracking-wide">ANZEIGE</h3>
            <SettingRow
                title="Alles zeigen"
                hint="Zeigt jedes Fenster; was noch nicht offen ist, ist grau und nennt den Grund."
            >
                <label className="btn-small flex items-center gap-2">
                    <input
                        type="checkbox"
                        checked={on}
                        onChange={(event) => {
                            setOn(event.target.checked);
                            router.post(
                                '/konto/alles-zeigen',
                                { zeigen: event.target.checked ? 'an' : 'aus' },
                                { preserveState: true, preserveScroll: true },
                            );
                        }}
                    />
                    Alles zeigen
                </label>
            </SettingRow>
        </div>
    );
}

export const accountWindows: WindowDef[] = [
    {
        key: 'konto',
        title: () => 'Einstellungen und Konto',
        render: (view) => (
            <>
                <ShowAll />
                <Sound numbers={(view.numbers ?? {}) as SoundNumbers} />
                <Account />
            </>
        ),
    },
];
