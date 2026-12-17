import { useForm } from '@inertiajs/react';
import AccountLayout, { Field, Submit } from '../../components/AccountLayout';

export default function PasswortVergessen() {
    const form = useForm({ email: '' });
    return (
        <AccountLayout title="Passwort vergessen">
            <p>Wir schicken dir einen Link, mit dem du ein neues Passwort setzt.</p>
            <form
                className="flex flex-col gap-4"
                onSubmit={(event) => {
                    event.preventDefault();
                    form.post('/passwort-vergessen');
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
                <Submit label="Link schicken" busy={form.processing} />
            </form>
        </AccountLayout>
    );
}
