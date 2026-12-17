import { useForm } from '@inertiajs/react';
import AccountLayout, { Field, Submit } from '../../components/AccountLayout';

interface Props {
    email: string;
    name: string;
    invitation: boolean;
    min_chars: number;
}

export default function Passwort({ email, name, invitation, min_chars }: Props) {
    const form = useForm({ password: '', password_confirmation: '' });
    const target = typeof window === 'undefined' ? '' : window.location.pathname;
    return (
        <AccountLayout title={invitation ? `Willkommen, ${name}` : 'Neues Passwort'}>
            <p>
                {invitation ? 'Setze dein Passwort, dann bist du im Spiel.' : 'Setze ein neues Passwort.'} Mindestens{' '}
                {min_chars} Zeichen.
            </p>
            <form
                className="flex flex-col gap-4"
                onSubmit={(event) => {
                    event.preventDefault();
                    form.post(target);
                }}
            >
                <Field
                    label="E-Mail-Adresse"
                    name="email"
                    autoComplete="username"
                    value={email}
                    readOnly
                    onChange={() => {}}
                />
                <Field
                    label="Passwort"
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
                <Submit label="Passwort setzen" busy={form.processing} />
            </form>
        </AccountLayout>
    );
}
