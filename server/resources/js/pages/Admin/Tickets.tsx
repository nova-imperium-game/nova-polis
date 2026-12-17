// The categories of the tickets: add, rename, switch off and on (Sys/Tickets, #729).
import { router, useForm } from '@inertiajs/react';
import { useState } from 'react';
import AdminLayout from '../../components/AdminLayout';

interface Category {
    id: number;
    name: string;
    active: boolean;
}

const FIELD = 'rounded border border-[#c9a227]/40 bg-transparent px-2';
const BUTTON = 'rounded bg-[#c9a227] px-2 text-[#0b0d12]';

function CategoryRow({ category }: { category: Category }) {
    const [name, setName] = useState(category.name);
    return (
        <tr className="border-t border-[#c9a227]/20">
            <td className="py-1 pr-4">
                <input
                    aria-label="Name"
                    className={FIELD}
                    value={name}
                    onChange={(event) => setName(event.target.value)}
                />
            </td>
            <td className="pr-4">{category.active ? 'an' : 'aus'}</td>
            <td className="flex gap-2 py-1">
                <button
                    type="button"
                    className={BUTTON}
                    onClick={() => router.post(`/admin/tickets/${category.id}/name`, { name })}
                >
                    Umbenennen
                </button>
                <button
                    type="button"
                    className={BUTTON}
                    onClick={() =>
                        router.post(`/admin/tickets/${category.id}/schalter`, {
                            active: !category.active,
                        })
                    }
                >
                    {category.active ? 'Abschalten' : 'Einschalten'}
                </button>
            </td>
        </tr>
    );
}

export default function Tickets({ categories }: { categories: Category[] }) {
    const form = useForm({ name: '' });
    return (
        <AdminLayout title="Tickets">
            <table aria-label="Kategorien" className="w-full text-left">
                <thead>
                    <tr>
                        <th>Kategorie</th>
                        <th>Angeboten</th>
                        <th />
                    </tr>
                </thead>
                <tbody>
                    {categories.map((category) => (
                        <CategoryRow key={`${category.id}:${category.name}`} category={category} />
                    ))}
                </tbody>
            </table>
            <form
                aria-label="Kategorie anlegen"
                className="mt-6 flex items-center gap-2"
                onSubmit={(event) => {
                    event.preventDefault();
                    form.post('/admin/tickets', { onSuccess: () => form.reset() });
                }}
            >
                <label className="flex items-center gap-2">
                    Name
                    <input
                        className={FIELD}
                        value={form.data.name}
                        onChange={(event) => form.setData('name', event.target.value)}
                    />
                </label>
                <button type="submit" className={BUTTON} disabled={form.processing}>
                    Anlegen
                </button>
            </form>
        </AdminLayout>
    );
}
