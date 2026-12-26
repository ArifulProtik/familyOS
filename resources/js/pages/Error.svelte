<script lang="ts">
    import { Link } from '@inertiajs/svelte';

    import { BrandMark } from '@/components/ui';

    interface Props {
        error: {
            status: number;
            message: string;
        };
    }

    let { error }: Props = $props();
</script>

<svelte:head>
    <title>{error.status} — cupcake</title>
</svelte:head>

<div class="bg-canvas text-ink flex min-h-screen flex-col px-6 py-8">
    <header class="mx-auto w-full max-w-5xl">
        <Link
            href="/"
            class="focus-visible:outline-accent inline-flex rounded-lg focus-visible:outline-2 focus-visible:outline-offset-4"
        >
            <BrandMark />
        </Link>
    </header>

    <main class="flex flex-1 items-center justify-center">
        <div class="animate-cupcake-enter text-center">
            <p class="text-ink text-[64px] leading-none font-semibold tracking-[-0.04em] tabular-nums">
                {error.status}
            </p>
            <p class="text-ink-muted mt-3 text-[15px]">{error.message}</p>
            <div class="mt-6">
                <Link
                    href="/"
                    class="border-line bg-surface text-ink hover:border-line-strong hover:bg-surface-subtle/60 focus-visible:outline-accent inline-flex h-10 items-center justify-center rounded-xl border px-4 text-[14px] font-medium transition-[background-color,border-color] focus-visible:outline-2 focus-visible:outline-offset-2"
                >
                    Back to home
                </Link>
            </div>
        </div>
    </main>
</div>
