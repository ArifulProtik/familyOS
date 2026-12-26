<script lang="ts">
    interface Props {
        size?: 'sm' | 'md';
        showWordmark?: boolean;
        class?: string;
    }

    let { size = 'md', showWordmark = true, class: className = '' }: Props = $props();

    const iconSize = $derived(size === 'sm' ? 'h-6 w-6' : 'h-7 w-7');
    const textSize = $derived(size === 'sm' ? 'text-[15px]' : 'text-[17px]');
</script>

<span class="inline-flex items-center gap-2.5 select-none {className}">
    <svg viewBox="0 0 28 28" fill="none" aria-hidden="true" class="{iconSize} text-ink shrink-0">
        <rect x="2" y="2" width="24" height="24" rx="7.5" fill="currentColor" fill-opacity="0.08" />
        <path
            d="M8.5 14.25C8.5 11.35 10.96 9 14 9C17.04 9 19.5 11.35 19.5 14.25"
            stroke="currentColor"
            stroke-width="1.75"
            stroke-linecap="round"
        />
        <path
            d="M7.5 14.75H20.5L18.95 19.45C18.75 20.08 18.17 20.5 17.51 20.5H10.49C9.83 20.5 9.25 20.08 9.05 19.45L7.5 14.75Z"
            stroke="currentColor"
            stroke-width="1.75"
            stroke-linejoin="round"
        />
        <circle cx="14" cy="7.25" r="1.25" fill="var(--cupcake-accent)" />
    </svg>
    {#if showWordmark}
        <span class="{textSize} text-ink font-semibold tracking-[-0.02em]">cupcake</span>
    {/if}
</span>
