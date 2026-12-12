// The windows of the shell itself.
import { SheetBody } from '../shell/Band';
import type { WindowDef } from './types';

export const coreWindows: WindowDef[] = [
    {
        // The sheet of the band, detached (the study's `ldet`).
        key: 'lage',
        local: true,
        title: () => 'Lage',
        render: (_view, shell) => <SheetBody notices={shell.notices} />,
    },
];
