// The windows of the map (okf/architecture/map.md): the detail window of what
// was picked on the map, the `#sel` of the study. Its view comes from the
// server (server/src/game/map.rs); the systems fill it per kind later.
import { showOnMap } from '../map/Karte';
import type { WindowDef } from './types';

export const mapWindows: WindowDef[] = [
    {
        key: 'auswahl',
        title: (_key, view) => (typeof view?.name === 'string' ? view.name : 'Auswahl'),
        render: (view) => (
            <div>
                <p>
                    {String(view.kind)} {String(view.path)}
                    {view.owned === true ? ' · deine Welt' : ''}
                </p>
                <button type="button" className="btn-small mt-2" onClick={() => showOnMap(String(view.target))}>
                    Auf der Karte zeigen
                </button>
            </div>
        ),
    },
];
