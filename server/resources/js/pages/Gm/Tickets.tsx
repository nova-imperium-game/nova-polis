// The table of the tickets on the GM surface (Sys/Tickets, #729).
import { Link } from '@inertiajs/react';
import GmLayout from '../../components/GmLayout';
import { statusLabel } from '../../windows/Tickets';

interface Ticket {
    id: number;
    text: string;
    category: string;
    realm: string;
    status: string;
    when: string;
}

export default function Tickets({ tickets, admin }: { tickets: Ticket[]; admin: boolean }) {
    return (
        <GmLayout title="Tickets" admin={admin}>
            <table className="w-full text-left">
                <thead>
                    <tr>
                        <th>Text</th>
                        <th>Kategorie</th>
                        <th>Reich</th>
                        <th>Stand</th>
                        <th>Zeit</th>
                    </tr>
                </thead>
                <tbody>
                    {tickets.map((ticket) => (
                        <tr key={ticket.id} className="border-t border-[#c9a227]/20">
                            <td className="pr-4">
                                <Link href={`/gm/tickets/${ticket.id}`} className="underline">
                                    {ticket.text}
                                </Link>
                            </td>
                            <td className="pr-4">{ticket.category}</td>
                            <td className="pr-4">{ticket.realm}</td>
                            <td className="pr-4">{statusLabel(ticket.status)}</td>
                            <td className="pr-4">{ticket.when}</td>
                        </tr>
                    ))}
                </tbody>
            </table>
            {tickets.length === 0 && <p>Keine Tickets in dieser Runde.</p>}
        </GmLayout>
    );
}
