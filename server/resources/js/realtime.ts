// The websocket of a round (Reverb, okf/architecture/system.md „Realtime“).
// The server shares where the websocket server is (`realtime`); a page of a
// round listens on its private channel and reloads what changed.
import { router, usePage } from '@inertiajs/react';
import Echo from 'laravel-echo';
import Pusher from 'pusher-js';
import { useEffect } from 'react';

/** Where browsers reach the websocket server. */
export interface Realtime {
    key: string;
    host: string;
    port: string;
    scheme: string;
}

/** What every page shares. */
export interface Shared {
    realtime: Realtime | null;
    account: { name: string; role: string; round: number | null } | null;
    [key: string]: unknown;
}

let connection: Echo<'reverb'> | null = null;

function xsrf(): string {
    const cookie = document.cookie.split('; ').find((entry) => entry.startsWith('XSRF-TOKEN='));
    return cookie ? decodeURIComponent(cookie.split('=').slice(1).join('=')) : '';
}

function connect(settings: Realtime): Echo<'reverb'> {
    if (connection) return connection;
    const port = Number(settings.port);
    connection = new Echo({
        broadcaster: 'reverb',
        Pusher,
        namespace: false,
        key: settings.key,
        wsHost: settings.host,
        wsPort: port,
        wssPort: port,
        forceTLS: settings.scheme === 'https',
        enabledTransports: ['ws', 'wss'],
        authEndpoint: '/broadcasting/auth',
        auth: { headers: { 'X-XSRF-TOKEN': xsrf() } },
    });
    return connection;
}

/** Reloads the given props whenever the round changes, and once the channel
 * is open, so nothing that happened while connecting is missed. */
export function useRound(round: number | null | undefined, only: string[]) {
    const { realtime } = usePage<Shared>().props;
    const keys = only.join(',');
    useEffect(() => {
        if (!realtime || !round) return;
        const echo = connect(realtime);
        const name = `round.${round}`;
        const reload = () => router.reload({ only: keys.split(',') });
        const channel = echo.private(name);
        channel.listen('RoundChanged', reload);
        channel.subscribed(reload);
        return () => {
            channel.stopListening('RoundChanged');
            echo.leave(name);
        };
    }, [realtime, round, keys]);
}
