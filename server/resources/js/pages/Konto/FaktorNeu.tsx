import { useForm } from '@inertiajs/react';
import AccountLayout, { Field, Submit } from '../../components/AccountLayout';

export default function FaktorNeu({ email, name }: { email: string; name: string }) {
    const form = useForm({ password: '' });
    return (
        <AccountLayout title="Neuer zweiter Faktor">
            <p>
                Die Verwaltung hat den zweiten Faktor von {name} ({email}) zurückgesetzt. Bestätige mit deinem Passwort,
                dann richtest du den neuen ein.
            </p>
            <form
                className="flex flex-col gap-4"
                onSubmit={(event) => {
                    event.preventDefault();
                    form.post(window.location.pathname, { onFinish: () => form.reset('password') });
                }}
            >
                <Field
                    label="Passwort"
                    name="password"
                    type="password"
                    autoComplete="current-password"
                    value={form.data.password}
                    error={form.errors.password}
                    onChange={(value) => form.setData('password', value)}
                />
                <Submit label="Weiter" busy={form.processing} />
            </form>
        </AccountLayout>
    );
}
