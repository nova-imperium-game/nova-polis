// The map in the slot of the shell: a click on a target opens the detail
// window `auswahl` (registered in ../windows/Karte.tsx), a click into the
// void closes it.
import { useMemo, useState } from 'react';
import { useShell } from '../shell/ShellContext';
import { hiddenKinds, useFilters } from './filters';
import Karte from './Karte';
import { Kartenfilter } from './Kartenfilter';
import type { Chart } from './scene';
import { SELECTION } from './selection';

export { SELECTION };

export function MapSlot({ chart }: { chart: Chart }) {
    const shell = useShell();
    const [selected, setSelected] = useState<string | null>(null);
    const filters = useFilters();
    const hidden = useMemo(() => hiddenKinds(filters), [filters]);
    return (
        <div className="mt-4">
            <div className="h-[70vh]">
                <Karte
                    chart={chart}
                    hidden={hidden}
                    selected={selected}
                    onSelect={(target) => {
                        setSelected(target);
                        if (target) shell.open(SELECTION, target);
                        else shell.close(SELECTION);
                    }}
                />
            </div>
            <Kartenfilter />
        </div>
    );
}
