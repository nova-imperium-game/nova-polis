import { useForm } from '@inertiajs/react';
import AccountLayout, { Field, Submit } from '../../components/AccountLayout';

export default function Code() {
    const form = useForm({ code: '' });
    return (
        <AccountLayout title="Zweiter Faktor">
            <p>Gib den Code aus deiner Authenticator-App ein, oder einen deiner Wiederherstellungscodes.</p>
            <form
                className="flex flex-col gap-4"
                onSubmit={(event) => {
                    event.preventDefault();
                    form.post('/anmelden/code', { onFinish: () => form.reset('code') });
                }}
            >
                <Field
                    label="Code"
                    name="code"
                    autoComplete="one-time-code"
                    value={form.data.code}
                    error={form.errors.code}
                    onChange={(value) => form.setData('code', value)}
                />
                <Submit label="Bestätigen" busy={form.processing} />
            </form>
        </AccountLayout>
    );
}
