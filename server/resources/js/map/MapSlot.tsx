// The map in the slot of the shell: a click on a target opens the detail
// window `auswahl` (registered in ../windows/Karte.tsx), a click into the
// void closes it.
import { useState } from 'react';
import { useShell } from '../shell/ShellContext';
import Karte from './Karte';
import type { Chart } from './scene';

export const SELECTION = 'auswahl';

export function MapSlot({ chart }: { chart: Chart }) {
    const shell = useShell();
    const [selected, setSelected] = useState<string | null>(null);
    return (
        <div className="mt-4 h-[70vh]">
            <Karte
                chart={chart}
                selected={selected}
                onSelect={(target) => {
                    setSelected(target);
                    if (target) shell.open(SELECTION, target);
                    else shell.close(SELECTION);
                }}
            />
        </div>
    );
}
