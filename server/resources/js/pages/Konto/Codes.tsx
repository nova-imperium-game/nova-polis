import { Link } from '@inertiajs/react';
import AccountLayout from '../../components/AccountLayout';

export default function Codes({ codes }: { codes: string[] }) {
    return (
        <AccountLayout title="Wiederherstellungscodes">
            {codes.length > 0 ? (
                <>
                    <p>
                        Bewahre diese Codes sicher auf. Jeder gilt einmal, wenn du deine App verlierst. Sie werden nur
                        jetzt angezeigt.
                    </p>
                    <ul className="font-mono text-sm" aria-label="Codes">
                        {codes.map((code) => (
                            <li key={code}>{code}</li>
                        ))}
                    </ul>
                </>
            ) : (
                <p>Die Codes wurden schon angezeigt.</p>
            )}
            <Link href="/" className="underline">
                Weiter zum Spiel
            </Link>
        </AccountLayout>
    );
}
