// The frame of the surface of the game master (/gm, #168): its own
// navigation, the refusal of the last intervention and the page. A system
// adds a page with one entry in PAGES.
import { Link, usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';

/** The pages of the surface, in the order of the navigation. */
export const PAGES = [
    { href: '/gm/reiche', label: 'Reiche' },
    { href: '/gm/tickets', label: 'Tickets' },
];

/** The label of a page; the tickets carry the count of the open ones. */
function labelOf(entry: { href: string; label: string }, waiting: number): string {
    return entry.href === '/gm/tickets' && waiting > 0 ? `${entry.label} (${waiting})` : entry.label;
}

/** The frame of the GM surface; an admin also gets the way back to the panel. */
export default function GmLayout({ title, admin, children }: { title: string; admin: boolean; children: ReactNode }) {
    const page = usePage<{ waiting_tickets?: number | null }>();
    const refusal = page.flash.refusal;
    const waiting = page.props.waiting_tickets ?? 0;
    return (
        <main className="min-h-screen bg-[#0b0d12] p-8 text-[#e8e4d8]">
            <h1 className="text-3xl">Spielleitung: {title}</h1>
            <nav className="mt-4 flex gap-4" aria-label="Spielleitung">
                {PAGES.map((entry) => (
                    <Link key={entry.href} href={entry.href} className="underline">
                        {labelOf(entry, waiting)}
                    </Link>
                ))}
                {admin && (
                    <Link href="/admin" className="underline">
                        Verwaltung
                    </Link>
                )}
            </nav>
            {typeof refusal === 'string' && (
                <p role="alert" className="mt-4 text-[#e07a5f]">
                    {refusal}
                </p>
            )}
            <div className="mt-6">{children}</div>
        </main>
    );
}
