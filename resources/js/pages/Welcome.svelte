<script lang="ts">
    import { Link, page, router } from '@inertiajs/svelte';

    import AbstractGlassArt from '@/components/art/AbstractGlassArt.svelte';
    import { BrandMark, Button, Surface } from '@/components/ui';
    import type { User } from '@/types';

    interface Props {
        laravelVersion: string;
    }

    let { laravelVersion }: Props = $props();

    const user = $derived((page.props.auth as { user: User | null } | undefined)?.user ?? null);

    let loggingOut = $state(false);

    function logout() {
        loggingOut = true;
        router.post('/logout', {}, { onFinish: () => (loggingOut = false) });
    }
</script>

<svelte:head>
    <title>cupcake</title>
</svelte:head>

<div class="bg-canvas text-ink flex min-h-screen flex-col">
    <header class="mx-auto flex w-full max-w-5xl items-center justify-between px-6 py-6 sm:px-8">
        <BrandMark />
        <nav class="flex items-center gap-2.5">
            {#if user}
                <Button variant="secondary" size="sm" loading={loggingOut} onclick={logout}>Sign out</Button>
            {:else}
                <Link
                    href="/login"
                    class="text-ink hover:bg-surface-subtle focus-visible:outline-accent inline-flex h-9 items-center rounded-[10px] px-3.5 text-[13px] font-medium transition-colors focus-visible:outline-2 focus-visible:outline-offset-2"
                >
                    Sign in
                </Link>
                <Link
                    href="/register"
                    class="bg-primary text-primary-ink hover:bg-primary-hover focus-visible:outline-accent inline-flex h-9 items-center rounded-[10px] px-3.5 text-[13px] font-medium transition-[background-color,transform] focus-visible:outline-2 focus-visible:outline-offset-2 active:scale-[0.985]"
                >
                    Create account
                </Link>
            {/if}
        </nav>
    </header>

    <main class="mx-auto flex w-full max-w-5xl flex-1 flex-col justify-center px-6 py-8 sm:px-8">
        <div class="grid items-center gap-10 lg:grid-cols-[1.05fr_1fr] lg:gap-12">
            <div class="animate-cupcake-enter">
                <h1 class="text-[40px] leading-[1.08] font-semibold tracking-[-0.03em] text-balance sm:text-[48px]">
                    {#if user}
                        Welcome, {user.name}.
                    {:else}
                        Say hello with more than text.
                    {/if}
                </h1>
                <p class="text-ink-muted mt-4 max-w-[44ch] text-[16px] leading-relaxed">
                    {#if user}
                        You're signed in as {user.email}. Your avatar studio, contacts, and chat space are coming up
                        next.
                    {:else}
                        A quiet, expressive chat space with customizable 3D avatars, hover animations, and instant QR
                        connections.
                    {/if}
                </p>

                <div class="mt-8 flex flex-wrap items-center gap-3">
                    {#if user}
                        <Button variant="secondary" loading={loggingOut} onclick={logout}>Sign out</Button>
                    {:else}
                        <Link
                            href="/register"
                            class="bg-primary text-primary-ink hover:bg-primary-hover focus-visible:outline-accent inline-flex h-12 items-center justify-center rounded-xl px-6 text-[15px] font-medium transition-[background-color,transform] focus-visible:outline-2 focus-visible:outline-offset-2 active:scale-[0.985]"
                        >
                            Get started
                        </Link>
                        <Link
                            href="/login"
                            class="border-line bg-surface text-ink hover:border-line-strong hover:bg-surface-subtle/60 focus-visible:outline-accent inline-flex h-12 items-center justify-center rounded-xl border px-6 text-[15px] font-medium transition-[background-color,border-color,transform] focus-visible:outline-2 focus-visible:outline-offset-2 active:scale-[0.985]"
                        >
                            Sign in
                        </Link>
                    {/if}
                </div>
            </div>

            <div class="h-72 w-full sm:h-96 lg:h-[460px]">
                <AbstractGlassArt class="h-full w-full" />
            </div>
        </div>
    </main>

    <footer
        class="text-ink-muted mx-auto flex w-full max-w-5xl items-center justify-between px-6 py-6 text-[12px] sm:px-8"
    >
        <span>&copy; {new Date().getFullYear()} cupcake</span>
        <Surface variant="subtle" class="rounded-full px-3 py-1 tabular-nums">Laravel Rust v{laravelVersion}</Surface>
    </footer>
</div>
