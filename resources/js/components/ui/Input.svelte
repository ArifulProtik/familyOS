<script lang="ts">
    import type { Snippet } from 'svelte';
    import type { HTMLInputAttributes } from 'svelte/elements';

    interface Props extends HTMLInputAttributes {
        id: string;
        label?: string;
        error?: string;
        hint?: string;
        labelTrailing?: Snippet;
        trailing?: Snippet;
    }

    let {
        id,
        label,
        error,
        hint,
        value = $bindable(''),
        labelTrailing,
        trailing,
        class: className = '',
        ...rest
    }: Props = $props();

    const describedBy = $derived(
        [error ? `${id}-error` : null, hint && !error ? `${id}-hint` : null].filter(Boolean).join(' ') || undefined,
    );
</script>

<div class="w-full">
    {#if label || labelTrailing}
        <div class="mb-1.5 flex items-baseline justify-between gap-3">
            {#if label}
                <label for={id} class="text-ink text-[13px] font-medium">
                    {label}
                </label>
            {/if}
            {#if labelTrailing}
                {@render labelTrailing()}
            {/if}
        </div>
    {/if}

    <div class="relative">
        <input
            {id}
            bind:value
            aria-invalid={error ? 'true' : undefined}
            aria-describedby={describedBy}
            class="bg-surface text-ink placeholder:text-ink-muted/80 read-only:bg-surface-subtle/60 read-only:text-ink-muted h-11 w-full rounded-xl border px-3.5 text-[15px] transition-[border-color,box-shadow,background-color] duration-150 ease-out focus:outline-none disabled:cursor-not-allowed disabled:opacity-60 {error
                ? 'border-danger focus:border-danger focus:shadow-[0_0_0_3.5px_var(--cupcake-danger-line)]'
                : 'border-line hover:border-line-strong focus:border-accent focus:shadow-[0_0_0_3.5px_var(--cupcake-accent-ring)]'} {trailing
                ? 'pr-11'
                : ''} {className}"
            {...rest}
        />

        {#if trailing}
            <div class="absolute inset-y-0 right-0 flex items-center pr-2">
                {@render trailing()}
            </div>
        {/if}
    </div>

    {#if error}
        <p id="{id}-error" role="alert" class="text-danger mt-1.5 text-[13px] leading-snug">
            {error}
        </p>
    {:else if hint}
        <p id="{id}-hint" class="text-ink-muted mt-1.5 text-[13px] leading-snug">
            {hint}
        </p>
    {/if}
</div>
