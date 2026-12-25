<script lang="ts">
    interface Props {
        laravelVersion: string;
    }

    let { laravelVersion }: Props = $props();
</script>

<svelte:head>
    <title>familyOS</title>
</svelte:head>

<div
    class="flex min-h-screen flex-col items-center justify-center bg-[#FDFDFC] p-6 text-[#1b1b18] dark:bg-[#0a0a0a] dark:text-[#EDEDEC]"
>
    <main
        class="w-full max-w-xl rounded-xl border border-black/10 bg-white p-8 shadow-sm dark:border-white/10 dark:bg-[#161615]"
    >
        <p class="mb-2 text-xs font-medium tracking-widest text-[#706f6c] uppercase dark:text-[#A1A09A]">
            Initial Setup
        </p>
        <h1 class="mb-3 font-serif text-4xl font-normal tracking-tight">familyOS</h1>
        <p class="mb-6 text-sm leading-relaxed text-[#706f6c] dark:text-[#A1A09A]">
            Laravel Rust + Inertia + Svelte 5 + Tailwind CSS + PostgreSQL is up and ready.
        </p>

        <div class="flex flex-wrap gap-2 text-xs">
            <span
                class="rounded-full border border-black/10 bg-black/[0.03] px-3 py-1 dark:border-white/10 dark:bg-white/[0.05]"
            >
                Laravel Rust v{laravelVersion}
            </span>
            <span
                class="rounded-full border border-black/10 bg-black/[0.03] px-3 py-1 dark:border-white/10 dark:bg-white/[0.05]"
            >
                Svelte 5
            </span>
            <span
                class="rounded-full border border-black/10 bg-black/[0.03] px-3 py-1 dark:border-white/10 dark:bg-white/[0.05]"
            >
                PostgreSQL
            </span>
            <span
                class="rounded-full border border-black/10 bg-black/[0.03] px-3 py-1 dark:border-white/10 dark:bg-white/[0.05]"
            >
                Bun
            </span>
        </div>
    </main>
</div>
