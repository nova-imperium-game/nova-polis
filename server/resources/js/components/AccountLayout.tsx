import { usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';

/** The frame of the account pages: login, sign-up, password, second factor. */
export default function AccountLayout({ title, children }: { title: string; children: ReactNode }) {
    const { status, refused } = usePage().flash;
    return (
        <main className="min-h-screen bg-[#0b0d12] p-8 text-[#e8e4d8]">
            <div className="mx-auto max-w-md">
                <p className="text-sm text-[#c9a227]">Nova Polis</p>
                <h1 className="text-3xl">{title}</h1>
                {typeof status === 'string' && (
                    <p role="status" className="mt-4 text-[#81b29a]">
                        {status}
                    </p>
                )}
                {typeof refused === 'string' && (
                    <p role="alert" className="mt-4 text-[#e07a5f]">
                        {refused}
                    </p>
                )}
                <div className="mt-6 flex flex-col gap-4">{children}</div>
            </div>
        </main>
    );
}

/** A labelled input with its error. */
export function Field({
    label,
    name,
    type = 'text',
    value,
    error,
    autoComplete,
    onChange,
    readOnly = false,
}: {
    label: string;
    name: string;
    type?: string;
    value: string;
    error?: string;
    autoComplete?: string;
    onChange: (value: string) => void;
    readOnly?: boolean;
}) {
    const hint = error ? `${name}-fehler` : undefined;
    return (
        <label className="flex flex-col gap-1">
            {label}
            <input
                className="rounded border border-[#c9a227]/40 bg-transparent px-2 py-1"
                name={name}
                type={type}
                value={value}
                autoComplete={autoComplete}
                readOnly={readOnly}
                aria-invalid={error ? true : undefined}
                aria-describedby={hint}
                onChange={(event) => onChange(event.target.value)}
            />
            {error && (
                <span id={hint} role="alert" className="text-sm text-[#e07a5f]">
                    {error}
                </span>
            )}
        </label>
    );
}

/** The main button of a form. */
export function Submit({ label, busy }: { label: string; busy: boolean }) {
    return (
        <button type="submit" className="rounded bg-[#c9a227] px-3 py-1 text-[#0b0d12]" disabled={busy}>
            {label}
        </button>
    );
}
