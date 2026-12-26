<script lang="ts">
    import { Link, useForm } from '@inertiajs/svelte';

    import { Button, Input, PasswordInput } from '@/components/ui';
    import AuthLayout from '@/layouts/AuthLayout.svelte';

    interface Props {
        token: string;
        email: string;
    }

    let { token, email }: Props = $props();

    const form = useForm(() => ({
        token,
        email,
        password: '',
        password_confirmation: '',
    }));

    function submit(event: SubmitEvent) {
        event.preventDefault();
        form.post('/reset-password', {
            onFinish: () => form.reset('password', 'password_confirmation'),
        });
    }
</script>

<svelte:head>
    <title>Choose a new password — cupcake</title>
</svelte:head>

<AuthLayout title="Set a new password" subtitle="Choose a strong password to finish securing your account.">
    <form onsubmit={submit} class="space-y-4" novalidate>
        <input type="hidden" name="token" value={form.token} />

        <Input
            id="email"
            name="email"
            type="email"
            label="Email"
            autocomplete="username"
            readonly
            bind:value={form.email}
            error={form.errors.email}
        />

        <PasswordInput
            id="password"
            name="password"
            label="New password"
            placeholder="Create a new password"
            autocomplete="new-password"
            hint="Use at least 8 characters."
            required
            bind:value={form.password}
            error={form.errors.password}
        />

        <PasswordInput
            id="password_confirmation"
            name="password_confirmation"
            label="Confirm new password"
            placeholder="Re-enter your new password"
            autocomplete="new-password"
            required
            bind:value={form.password_confirmation}
            error={form.errors.password_confirmation}
        />

        <div class="pt-1">
            <Button type="submit" fullWidth size="lg" loading={form.processing}>
                {form.processing ? 'Updating password...' : 'Update password'}
            </Button>
        </div>
    </form>

    {#snippet footer()}
        <p class="text-center">
            <Link
                href="/login"
                class="text-accent hover:text-accent-hover focus-visible:outline-accent rounded font-medium underline-offset-4 transition-colors hover:underline focus-visible:outline-2 focus-visible:outline-offset-2"
            >
                Back to sign in
            </Link>
        </p>
    {/snippet}
</AuthLayout>
