import { Link, usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';

const TABS = [
    { href: '/admin/zahlen', label: 'Zahlen' },
    { href: '/admin/protokoll', label: 'Protokoll' },
    { href: '/admin/einladungen', label: 'Einladungen' },
    { href: '/admin/uhr', label: 'Uhr' },
    { href: '/admin/stufen', label: 'Stufen' },
    { href: '/admin/runden', label: 'Runden' },
];

/** The frame of the admin panel: the tabs and the page. */
export default function AdminLayout({ title, children }: { title: string; children: ReactNode }) {
    const refused = usePage().flash.refused;
    return (
        <main className="min-h-screen bg-[#0b0d12] p-8 text-[#e8e4d8]">
            <h1 className="text-3xl">Verwaltung: {title}</h1>
            <nav className="mt-4 flex gap-4" aria-label="Verwaltung">
                {TABS.map((entry) => (
                    <Link key={entry.href} href={entry.href} className="underline">
                        {entry.label}
                    </Link>
                ))}
                <Link href="/" className="underline">
                    Zum Spiel
                </Link>
            </nav>
            {typeof refused === 'string' && (
                <p role="alert" className="mt-4 text-[#e07a5f]">
                    {refused}
                </p>
            )}
            <div className="mt-6">{children}</div>
        </main>
    );
}
