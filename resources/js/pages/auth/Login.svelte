<script lang="ts">
    import { Link, page, useForm } from '@inertiajs/svelte';

    import { Alert, Button, Checkbox, Input, PasswordInput } from '@/components/ui';
    import AuthLayout from '@/layouts/AuthLayout.svelte';

    const form = useForm({
        email: '',
        password: '',
        remember: false,
    });

    const status = $derived(typeof page.props.status === 'string' ? page.props.status : null);

    function submit(event: SubmitEvent) {
        event.preventDefault();
        form.post('/login', {
            onFinish: () => form.reset('password'),
        });
    }
</script>

<svelte:head>
    <title>Sign in — cupcake</title>
</svelte:head>

<AuthLayout title="Welcome back" subtitle="Sign in to continue to cupcake.">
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

        <PasswordInput
            id="password"
            name="password"
            label="Password"
            placeholder="Enter your password"
            autocomplete="current-password"
            required
            bind:value={form.password}
            error={form.errors.password}
        >
            {#snippet labelTrailing()}
                <Link
                    href="/forgot-password"
                    class="text-accent hover:text-accent-hover focus-visible:outline-accent rounded text-[13px] font-medium transition-colors focus-visible:outline-2 focus-visible:outline-offset-2"
                >
                    Forgot password?
                </Link>
            {/snippet}
        </PasswordInput>

        <div class="pt-0.5">
            <Checkbox id="remember" name="remember" label="Keep me signed in" bind:checked={form.remember} />
        </div>

        <div class="pt-1">
            <Button type="submit" fullWidth size="lg" loading={form.processing}>
                {form.processing ? 'Signing in...' : 'Sign in'}
            </Button>
        </div>
    </form>

    {#snippet footer()}
        <p class="text-center">
            New to cupcake?
            <Link
                href="/register"
                class="text-accent hover:text-accent-hover focus-visible:outline-accent ml-1 rounded font-medium underline-offset-4 transition-colors hover:underline focus-visible:outline-2 focus-visible:outline-offset-2"
            >
                Create an account
            </Link>
        </p>
    {/snippet}
</AuthLayout>
