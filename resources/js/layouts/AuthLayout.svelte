<script lang="ts">
    import { Link } from '@inertiajs/svelte';
    import type { Snippet } from 'svelte';

    import AbstractGlassArt from '@/components/art/AbstractGlassArt.svelte';
    import { BrandMark } from '@/components/ui';

    interface Props {
        title: string;
        subtitle?: string;
        children: Snippet;
        footer?: Snippet;
    }

    let { title, subtitle, children, footer }: Props = $props();
</script>

<div class="bg-canvas text-ink grid min-h-screen grid-cols-1 lg:grid-cols-2">
    <!-- Form column -->
    <div class="flex flex-col px-6 py-7 sm:px-10 lg:px-14 lg:py-9">
        <header class="shrink-0">
            <Link
                href="/"
                class="focus-visible:outline-accent inline-flex rounded-lg focus-visible:outline-2 focus-visible:outline-offset-4"
            >
                <BrandMark />
            </Link>
        </header>

        <!-- Compact art band on mobile/tablet -->
        <div class="mt-6 h-28 w-full sm:h-36 lg:hidden">
            <AbstractGlassArt compact interactive={false} class="h-full w-full" />
        </div>

        <main class="flex flex-1 flex-col justify-center py-10 lg:py-12">
            <div class="animate-cupcake-enter mx-auto w-full max-w-[380px]">
                <h1
                    class="text-ink text-[28px] leading-[1.15] font-semibold tracking-[-0.025em] text-balance sm:text-[30px]"
                >
                    {title}
                </h1>
                {#if subtitle}
                    <p class="text-ink-muted mt-2 text-[15px] leading-relaxed">
                        {subtitle}
                    </p>
                {/if}

                <div class="mt-7">
                    {@render children()}
                </div>

                {#if footer}
                    <div class="text-ink-muted mt-7 text-[14px]">
                        {@render footer()}
                    </div>
                {/if}
            </div>
        </main>

        <footer class="text-ink-muted shrink-0 text-[12px]">
            &copy; {new Date().getFullYear()} cupcake
        </footer>
    </div>

    <!-- Abstract animated glass art panel (desktop) -->
    <aside class="hidden p-4 lg:block xl:p-5">
        <AbstractGlassArt class="h-[calc(100vh-2rem)] min-h-[600px] w-full xl:h-[calc(100vh-2.5rem)]" />
    </aside>
</div>
