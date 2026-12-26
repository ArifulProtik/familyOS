<script lang="ts">
    import type { Snippet } from 'svelte';

    interface Props {
        tone?: 'info' | 'success' | 'danger';
        children: Snippet;
        class?: string;
    }

    let { tone = 'info', children, class: className = '' }: Props = $props();

    const toneClasses: Record<NonNullable<Props['tone']>, string> = {
        info: 'border-line bg-surface-subtle/70 text-ink',
        success: 'border-success-line bg-success-surface text-success',
        danger: 'border-danger-line bg-danger-surface text-danger',
    };
</script>

<div
    role={tone === 'danger' ? 'alert' : 'status'}
    class="flex items-start gap-2.5 rounded-xl border px-3.5 py-3 text-[13.5px] leading-snug {toneClasses[
        tone
    ]} {className}"
>
    {#if tone === 'success'}
        <svg viewBox="0 0 20 20" fill="none" aria-hidden="true" class="mt-0.5 h-4 w-4 shrink-0">
            <circle cx="10" cy="10" r="8" stroke="currentColor" stroke-width="1.75" />
            <path
                d="M6.75 10.25L9 12.5L13.5 7.75"
                stroke="currentColor"
                stroke-width="1.75"
                stroke-linecap="round"
                stroke-linejoin="round"
            />
        </svg>
    {:else if tone === 'danger'}
        <svg viewBox="0 0 20 20" fill="none" aria-hidden="true" class="mt-0.5 h-4 w-4 shrink-0">
            <circle cx="10" cy="10" r="8" stroke="currentColor" stroke-width="1.75" />
            <path d="M10 6.5V10.5M10 13.5H10.01" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" />
        </svg>
    {:else}
        <svg viewBox="0 0 20 20" fill="none" aria-hidden="true" class="text-accent mt-0.5 h-4 w-4 shrink-0">
            <circle cx="10" cy="10" r="8" stroke="currentColor" stroke-width="1.75" />
            <path d="M10 9.5V13.5M10 6.5H10.01" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" />
        </svg>
    {/if}
    <div class="min-w-0 flex-1">
        {@render children()}
    </div>
</div>
