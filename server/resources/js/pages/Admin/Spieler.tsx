import AdminLayout from '../../components/AdminLayout';

interface Player {
    seat: number;
    name: string;
    joined: string;
    ore: number;
    mines: number;
}

export default function Spieler({ player }: { player: Player }) {
    return (
        <AdminLayout title={`Spieler ${player.seat}`}>
            <dl className="grid grid-cols-[max-content_1fr] gap-x-4">
                <dt>Name</dt>
                <dd>{player.name}</dd>
                <dt>Beigetreten</dt>
                <dd>Spielzeit {player.joined}</dd>
                <dt>Erz</dt>
                <dd>{player.ore}</dd>
                <dt>Minen</dt>
                <dd>{player.mines}</dd>
            </dl>
        </AdminLayout>
    );
}
