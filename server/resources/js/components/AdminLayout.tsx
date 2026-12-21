import { Link, usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';

interface Entry {
    href: string;
    label: string;
}

/** The pages of the administration, grouped (#170). */
const GROUPS: { heading: string; entries: Entry[] }[] = [
    {
        heading: 'Überblick',
        entries: [
            { href: '/admin', label: 'Übersicht' },
            { href: '/admin/protokoll', label: 'Protokoll' },
            { href: '/admin/konten', label: 'Konten' },
            { href: '/admin/mehrfachkonten', label: 'Mehrfachkonten' },
        ],
    },
    {
        heading: 'Runde',
        entries: [
            { href: '/admin/zahlen', label: 'Zahlen' },
            { href: '/admin/preise', label: 'Preise' },
            { href: '/admin/einladungen', label: 'Einladungen' },
            { href: '/admin/uhr', label: 'Uhr' },
            { href: '/admin/stufen', label: 'Stufen' },
            { href: '/admin/runden', label: 'Runden' },
        ],
    },
];

/** Whether `href` is the page at `url` (the overview only for itself). */
function current(href: string, url: string): boolean {
    const path = url.split('?')[0] ?? url;
    return href === '/admin' ? path === href : path === href || path.startsWith(`${href}/`);
}

/**
 * The frame of the administration, its own surface (#170): a side bar
 * with the pages and the switch to the game masters' tools, the title and
 * the page.
 */
export default function AdminLayout({ title, children }: { title: string; children: ReactNode }) {
    const page = usePage();
    const refused = page.flash.refused;
    return (
        <div className="flex min-h-screen bg-[#0b0d12] text-[#e8e4d8]">
            <nav aria-label="Verwaltung" className="w-56 shrink-0 border-r border-[#c9a227]/30 bg-[#11141b] p-4">
                <p className="text-lg">Verwaltung</p>
                {GROUPS.map((group) => (
                    <div key={group.heading} className="mt-6">
                        <p className="text-xs tracking-wide text-[#e8e4d8]/60 uppercase">{group.heading}</p>
                        <ul className="mt-2 grid gap-1">
                            {group.entries.map((entry) => {
                                const here = current(entry.href, page.url);
                                return (
                                    <li key={entry.href}>
                                        <Link
                                            href={entry.href}
                                            aria-current={here ? 'page' : undefined}
                                            className={`flex min-h-11 items-center rounded px-2 ${
                                                here ? 'bg-[#c9a227]/20 text-[#c9a227]' : 'hover:bg-[#c9a227]/10'
                                            }`}
                                        >
                                            {entry.label}
                                        </Link>
                                    </li>
                                );
                            })}
                        </ul>
                    </div>
                ))}
                <div className="mt-6 border-t border-[#c9a227]/30 pt-4">
                    <a href="/gm" className="flex min-h-11 items-center rounded px-2 hover:bg-[#c9a227]/10">
                        Spielleitung
                    </a>
                </div>
            </nav>
            <main className="min-w-0 flex-1 p-8">
                <h1 className="text-3xl">{title}</h1>
                {typeof refused === 'string' && (
                    <p role="alert" className="mt-4 text-[#e07a5f]">
                        {refused}
                    </p>
                )}
                <div className="mt-6">{children}</div>
            </main>
        </div>
    );
}
