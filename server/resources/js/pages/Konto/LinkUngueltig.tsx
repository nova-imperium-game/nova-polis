import { Link } from '@inertiajs/react';
import AccountLayout from '../../components/AccountLayout';

export default function LinkUngueltig() {
    return (
        <AccountLayout title="Link ungültig">
            <p>Der Link ist abgelaufen oder wurde schon benutzt.</p>
            <p>
                Eine neue Einladung schickt dir die Verwaltung. Hast du schon ein Konto, setze dein Passwort über{' '}
                <Link href="/passwort-vergessen" className="underline">
                    Passwort vergessen
                </Link>{' '}
                neu.
            </p>
        </AccountLayout>
    );
}
