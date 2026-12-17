import { Link, router, useForm } from '@inertiajs/react';
import AccountLayout, { Field, Submit } from '../../components/AccountLayout';

interface Props {
    configured: boolean;
    removable?: boolean;
    required?: boolean;
    secret?: string;
    uri?: string;
    qr?: string;
}

export default function ZweiterFaktor({ configured, removable, required, secret, uri, qr }: Props) {
    const form = useForm({ code: '' });
    if (configured) {
        return (
            <AccountLayout title="Zweiter Faktor">
                <p>Dein Konto ist mit einer Authenticator-App geschützt.</p>
                {removable ? (
                    <button
                        type="button"
                        className="self-start underline"
                        onClick={() => router.post('/konto/zweiter-faktor/entfernen')}
                    >
                        Zweiten Faktor entfernen
                    </button>
                ) : (
                    <p>
                        Für die Verwaltung und die Spielleitung ist er Pflicht. Bei Verlust setzt die Verwaltung ihn
                        zurück.
                    </p>
                )}
                <Link href="/" className="underline">
                    Zum Spiel
                </Link>
            </AccountLayout>
        );
    }
    return (
        <AccountLayout title="Zweiten Faktor einrichten">
            {required && <p>Für die Verwaltung und die Spielleitung ist ein zweiter Faktor Pflicht.</p>}
            <p>Scanne den Code mit deiner Authenticator-App oder gib den Schlüssel von Hand ein.</p>
            {qr && (
                <div
                    className="w-56 self-start bg-white p-2"
                    role="img"
                    aria-label="QR-Code für die Authenticator-App"
                    dangerouslySetInnerHTML={{ __html: qr }}
                />
            )}
            <p className="break-all font-mono text-sm" aria-label="Schlüssel">
                {secret}
            </p>
            {uri && (
                <a href={uri} className="underline">
                    In der App auf diesem Gerät öffnen
                </a>
            )}
            <form
                className="flex flex-col gap-4"
                onSubmit={(event) => {
                    event.preventDefault();
                    form.post('/konto/zweiter-faktor', {
                        onFinish: () => form.reset('code'),
                    });
                }}
            >
                <Field
                    label="Code aus der App"
                    name="code"
                    autoComplete="one-time-code"
                    value={form.data.code}
                    error={form.errors.code}
                    onChange={(value) => form.setData('code', value)}
                />
                <Submit label="Einrichten" busy={form.processing} />
            </form>
        </AccountLayout>
    );
}
