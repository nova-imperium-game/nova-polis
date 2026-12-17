import { useForm } from '@inertiajs/react';
import AdminLayout from '../../components/AdminLayout';

interface Stage {
    index: number;
    name: string;
    reason: string;
}

interface Props {
    floor: number;
    stages: Stage[];
    time: string;
}

export default function StagesPage({ floor, stages, time }: Props) {
    const jump = useForm({ stufe: String(floor) });
    return (
        <AdminLayout title="Stufen">
            <p>
                Kein Spieler der Runde steht unter diesem Stadium. Spielzeit <span>{time}</span>
            </p>
            <form
                className="mt-4 flex items-center gap-2"
                onSubmit={(event) => {
                    event.preventDefault();
                    jump.post('/admin/stufen');
                }}
            >
                <label className="flex items-center gap-2">
                    Stufe-Boden
                    <select
                        className="rounded border border-[#c9a227]/40 bg-transparent px-2 py-1"
                        value={jump.data.stufe}
                        onChange={(event) => jump.setData('stufe', event.target.value)}
                    >
                        {stages.map((stage) => (
                            <option key={stage.index} value={String(stage.index)}>
                                {stage.index}. {stage.name}
                            </option>
                        ))}
                    </select>
                </label>
                <button
                    type="submit"
                    className="rounded bg-[#c9a227] px-3 py-1 text-[#0b0d12]"
                    disabled={jump.processing}
                >
                    Springen
                </button>
            </form>
            <ul className="mt-4">
                {stages.map((stage) => (
                    <li key={stage.index}>
                        {stage.index}. {stage.name}
                        {stage.reason && <small className="ml-2 opacity-70">{stage.reason}</small>}
                    </li>
                ))}
            </ul>
        </AdminLayout>
    );
}
