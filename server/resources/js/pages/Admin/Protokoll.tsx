import { useState } from 'react';
import AdminLayout from '../../components/AdminLayout';

interface Line {
    key: string;
    when: string;
    role: string;
    actor: string;
    action: string;
    subject: string;
    detail: string;
}

export default function Protokoll({ lines }: { lines: Line[] }) {
    const [who, setWho] = useState('');
    const wanted = who.trim().toLowerCase();
    const shown = wanted
        ? lines.filter((line) => line.role !== 'admin' && line.actor.toLowerCase().includes(wanted))
        : lines;
    return (
        <AdminLayout title="Protokoll">
            <label className="flex items-center gap-2">
                Spieler
                <input
                    className="rounded border border-[#c9a227]/40 bg-transparent px-2"
                    value={who}
                    onChange={(event) => setWho(event.target.value)}
                />
            </label>
            <table className="mt-4 w-full text-left">
                <thead>
                    <tr>
                        <th>Zeit</th>
                        <th>Rolle</th>
                        <th>Wer</th>
                        <th>Aktion</th>
                        <th>Betreff</th>
                        <th>Einzelheiten</th>
                    </tr>
                </thead>
                <tbody>
                    {shown.map((line) => (
                        <tr key={line.key} className="border-t border-[#c9a227]/20">
                            <td className="pr-4 text-sm">{line.when}</td>
                            <td className="pr-4">{line.role}</td>
                            <td className="pr-4">{line.actor}</td>
                            <td className="pr-4 font-mono text-sm">{line.action}</td>
                            <td className="pr-4">{line.subject}</td>
                            <td>{line.detail}</td>
                        </tr>
                    ))}
                </tbody>
            </table>
        </AdminLayout>
    );
}
