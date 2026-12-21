import { useForm } from '@inertiajs/react';
import AccountLayout, { Field, Submit } from '../../components/AccountLayout';

export default function Registrieren({ min_chars }: { min_chars: number }) {
    const form = useForm({
        name: '',
        email: '',
        password: '',
        password_confirmation: '',
    });
    return (
        <AccountLayout title="Registrieren">
            <form
                className="flex flex-col gap-4"
                onSubmit={(event) => {
                    event.preventDefault();
                    form.post('/registrieren');
                }}
            >
                <Field
                    label="Name im Spiel"
                    name="name"
                    value={form.data.name}
                    error={form.errors.name}
                    onChange={(value) => form.setData('name', value)}
                />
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
                    label={`Passwort (mindestens ${min_chars} Zeichen)`}
                    name="password"
                    type="password"
                    autoComplete="new-password"
                    value={form.data.password}
                    error={form.errors.password}
                    onChange={(value) => form.setData('password', value)}
                />
                <Field
                    label="Passwort wiederholen"
                    name="password_confirmation"
                    type="password"
                    autoComplete="new-password"
                    value={form.data.password_confirmation}
                    onChange={(value) => form.setData('password_confirmation', value)}
                />
                <Submit label="Registrieren" busy={form.processing} />
            </form>
        </AccountLayout>
    );
}
