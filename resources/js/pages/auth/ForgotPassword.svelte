<script lang="ts">
    import { Link, page, useForm } from '@inertiajs/svelte';

    import { Alert, Button, Input } from '@/components/ui';
    import AuthLayout from '@/layouts/AuthLayout.svelte';

    const form = useForm({
        email: '',
    });

    const status = $derived(typeof page.props.status === 'string' ? page.props.status : null);

    function submit(event: SubmitEvent) {
        event.preventDefault();
        form.post('/forgot-password');
    }
</script>

<svelte:head>
    <title>Forgot password — cupcake</title>
</svelte:head>

<AuthLayout
    title="Reset your password"
    subtitle="Enter the email linked to your account and we'll send you a reset link."
>
    {#if status}
        <Alert tone="success" class="mb-5">
            {status}
        </Alert>
    {/if}

    <form onsubmit={submit} class="space-y-4" novalidate>
        <Input
            id="email"
            name="email"
            type="email"
            label="Email"
            placeholder="you@example.com"
            autocomplete="username"
            required
            bind:value={form.email}
            error={form.errors.email}
        />

        <div class="pt-1">
            <Button type="submit" fullWidth size="lg" loading={form.processing}>
                {form.processing ? 'Sending link...' : 'Send reset link'}
            </Button>
        </div>
    </form>

    {#snippet footer()}
        <p class="text-center">
            Remembered it?
            <Link
                href="/login"
                class="text-accent hover:text-accent-hover focus-visible:outline-accent ml-1 rounded font-medium underline-offset-4 transition-colors hover:underline focus-visible:outline-2 focus-visible:outline-offset-2"
            >
                Back to sign in
            </Link>
        </p>
    {/snippet}
</AuthLayout>
