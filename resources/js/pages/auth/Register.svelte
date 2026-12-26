<script lang="ts">
    import { Link, useForm } from '@inertiajs/svelte';

    import { Button, Input, PasswordInput } from '@/components/ui';
    import AuthLayout from '@/layouts/AuthLayout.svelte';

    const form = useForm({
        name: '',
        email: '',
        password: '',
        password_confirmation: '',
    });

    function submit(event: SubmitEvent) {
        event.preventDefault();
        form.post('/register', {
            onFinish: () => form.reset('password', 'password_confirmation'),
        });
    }
</script>

<svelte:head>
    <title>Create account — cupcake</title>
</svelte:head>

<AuthLayout title="Create your account" subtitle="Start with your details. You'll shape your avatar next.">
    <form onsubmit={submit} class="space-y-4" novalidate>
        <Input
            id="name"
            name="name"
            type="text"
            label="Name"
            placeholder="Your name"
            autocomplete="name"
            required
            bind:value={form.name}
            error={form.errors.name}
        />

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

        <PasswordInput
            id="password"
            name="password"
            label="Password"
            placeholder="Create a password"
            autocomplete="new-password"
            hint="Use at least 8 characters."
            required
            bind:value={form.password}
            error={form.errors.password}
        />

        <PasswordInput
            id="password_confirmation"
            name="password_confirmation"
            label="Confirm password"
            placeholder="Re-enter your password"
            autocomplete="new-password"
            required
            bind:value={form.password_confirmation}
            error={form.errors.password_confirmation}
        />

        <div class="pt-1">
            <Button type="submit" fullWidth size="lg" loading={form.processing}>
                {form.processing ? 'Creating account...' : 'Create account'}
            </Button>
        </div>
    </form>

    {#snippet footer()}
        <p class="text-center">
            Already have an account?
            <Link
                href="/login"
                class="text-accent hover:text-accent-hover focus-visible:outline-accent ml-1 rounded font-medium underline-offset-4 transition-colors hover:underline focus-visible:outline-2 focus-visible:outline-offset-2"
            >
                Sign in
            </Link>
        </p>
    {/snippet}
</AuthLayout>
