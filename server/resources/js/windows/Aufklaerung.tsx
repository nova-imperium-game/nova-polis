// The windows of scouting and espionage (okf/features/intel.md): a report,
// the window „Aufklärung“ and the trace map. The server sends the German
// texts; this file only draws them. Buttons carry `data-n`/`data-a`, so the
// shell runs them; picking a field of the trace map stays in the window.
import { useState } from 'react';
import type { WindowDef, WindowView } from './types';
import { Sections } from './Welt';

type Section = Parameters<typeof Sections>[0]['sections'][number];

interface Need {
    name: string;
    known: boolean;
}

interface Field {
    id: string;
    name: string;
    state: 'offen' | 'mein' | 'fremd' | 'fehlt';
    sub: string;
    text: string;
    hint: string;
    needs: Need[];
    share: boolean;
}

const STATE_CLASS: Record<Field['state'], string> = {
    offen: 'border-[#f1d27a] text-[#f1d27a]',
    mein: 'border-[#8ec3ff] text-[#8ec3ff]',
    fremd: 'border-[#e06050] text-[#e06050]',
    fehlt: 'border-dashed border-[#5d5348] text-[#8a7d6c]',
};

function Detail({ field }: { field: Field }) {
    return (
        <div className="mt-3 border-t border-[#c9a227]/30 pt-2" data-spur-detail={field.id}>
            <b>{field.name}</b>
            {field.text && <p className="text-sm opacity-90">{field.text}</p>}
            {field.hint && <p className="text-sm opacity-80">{field.hint}</p>}
            {field.needs.length > 0 && (
                <p className="text-sm">
                    Braucht:{' '}
                    {field.needs.map((need) => (
                        <span key={need.name} className={need.known ? 'text-[#9ccb76]' : 'text-[#e06050]'}>
                            {need.name}{' '}
                        </span>
                    ))}
                </p>
            )}
            {field.share && (
                <div className="mt-1 flex flex-wrap items-center gap-2">
                    <span className="text-sm text-[#8ec3ff]">Das weißt bisher nur du.</span>
                    <button type="button" className="btn-small" data-n="spshare" data-a={field.id}>
                        In die Karte eintragen
                    </button>
                </div>
            )}
        </div>
    );
}

function TraceMap({ view }: { view: WindowView }) {
    const fields = (view.fields as Field[] | undefined) ?? [];
    const [picked, setPicked] = useState<string | null>(null);
    const shown = fields.find((field) => field.id === picked) ?? fields[0];
    return (
        <div>
            <p className="text-sm">{typeof view.intro === 'string' ? view.intro : ''}</p>
            <p className="text-sm">{typeof view.reward === 'string' ? view.reward : ''}</p>
            <div className="mt-2 grid grid-cols-2 gap-1 sm:grid-cols-4" role="group" aria-label="Spurenkarte">
                {fields.map((field) => (
                    <button
                        key={field.id}
                        type="button"
                        className={`border px-2 py-1 text-left ${STATE_CLASS[field.state]}`}
                        aria-pressed={shown?.id === field.id}
                        data-n="spsel"
                        data-a={field.id}
                        data-local
                        onClick={() => setPicked(field.id)}
                    >
                        <span className="block text-sm">{field.name}</span>
                        <small className="block opacity-80">{field.sub}</small>
                    </button>
                ))}
            </div>
            {shown && <Detail field={shown} />}
        </div>
    );
}

const titled = (fallback: string) => (_key: string, view: WindowView | null) =>
    typeof view?.title === 'string' ? view.title : fallback;

const sectionsOf = (view: WindowView) => <Sections sections={(view.sections as Section[] | undefined) ?? []} />;

export const intelWindows: WindowDef[] = [
    { key: 'report:', prefix: true, title: titled('Bericht'), render: sectionsOf },
    { key: 'aufklaerung', title: titled('Aufklärung'), render: sectionsOf },
    { key: 'spuren', title: titled('Spurenkarte'), render: (view) => <TraceMap view={view} /> },
];
