interface System {
    key: string;
    built: boolean;
}

interface Props {
    systems: System[];
}

export default function Spiel({ systems }: Props) {
    const built = systems.filter((system) => system.built).length;
    return (
        <main className="min-h-screen bg-[#0b0d12] p-8 text-[#e8e4d8]">
            <h1 className="text-3xl">Nova Polis</h1>
            <p className="mt-4">
                Gebaut: {built} von {systems.length} Systemen.
            </p>
        </main>
    );
}
