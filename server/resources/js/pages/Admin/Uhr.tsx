import { router, useForm } from '@inertiajs/react';
import AdminLayout from '../../components/AdminLayout';

interface Props {
    running: boolean;
    time: string;
    may_fast_forward: boolean;
    longest: string;
}

export default function ClockPage({ running, time, may_fast_forward, longest }: Props) {
    const advance = useForm({ by: '' });
    return (
        <AdminLayout title="Uhr">
            <p role="status" className="text-xl">
                {running ? 'Die Spieluhr läuft' : 'Die Spieluhr steht'}
            </p>
            <p className="mt-2">
                Spielzeit <span data-testid="spielzeit">{time}</span>
            </p>
            <div className="mt-4 flex gap-2">
                {running ? (
                    <button
                        type="button"
                        className="rounded bg-[#c9a227] px-3 py-1 text-[#0b0d12]"
                        onClick={() => router.post('/admin/uhr/anhalten')}
                    >
                        Anhalten
                    </button>
                ) : (
                    <button
                        type="button"
                        className="rounded bg-[#c9a227] px-3 py-1 text-[#0b0d12]"
                        onClick={() => router.post('/admin/uhr/fortsetzen')}
                    >
                        Fortsetzen
                    </button>
                )}
            </div>
            {may_fast_forward && (
                <form
                    className="mt-6 flex items-center gap-2"
                    onSubmit={(event) => {
                        event.preventDefault();
                        advance.post('/admin/uhr/vorspulen', {
                            onSuccess: () => advance.reset(),
                        });
                    }}
                >
                    <label className="flex items-center gap-2">
                        Vorspulen um
                        <input
                            className="w-32 rounded border border-[#c9a227]/40 bg-transparent px-2"
                            placeholder="1h"
                            value={advance.data.by}
                            onChange={(event) => advance.setData('by', event.target.value)}
                        />
                    </label>
                    <button
                        type="submit"
                        className="rounded bg-[#c9a227] px-3 py-1 text-[#0b0d12]"
                        disabled={advance.processing}
                    >
                        Vorspulen
                    </button>
                    <span className="text-sm">höchstens {longest}; nie zurück</span>
                </form>
            )}
        </AdminLayout>
    );
}
