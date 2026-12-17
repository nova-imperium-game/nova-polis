import { Link, useForm } from '@inertiajs/react';
import AccountLayout, { Field, Submit } from '../../components/AccountLayout';

export default function Anmelden({ signup_open }: { signup_open: boolean }) {
    const form = useForm({ email: '', password: '' });
    return (
        <AccountLayout title="Anmelden">
            <form
                className="flex flex-col gap-4"
                onSubmit={(event) => {
                    event.preventDefault();
                    form.post('/anmelden', { onFinish: () => form.reset('password') });
                }}
            >
                <Field
                    label="E-Mail-Adresse"
                    name="email"
                    type="email"
                    autoComplete="username"
                    value={form.data.email}
                    error={form.errors.email}
                    onChange={(value) => form.setData('email', value)}
                />
                <Field
                    label="Passwort"
                    name="password"
                    type="password"
                    autoComplete="current-password"
                    value={form.data.password}
                    error={form.errors.password}
                    onChange={(value) => form.setData('password', value)}
                />
                <Submit label="Anmelden" busy={form.processing} />
            </form>
            <nav aria-label="Konto" className="flex flex-col gap-2">
                <Link href="/passwort-vergessen" className="underline">
                    Passwort vergessen
                </Link>
                {signup_open && (
                    <Link href="/registrieren" className="underline">
                        Neues Konto registrieren
                    </Link>
                )}
            </nav>
        </AccountLayout>
    );
}
