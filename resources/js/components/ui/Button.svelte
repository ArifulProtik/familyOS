<script lang="ts">
    import type { Snippet } from 'svelte';
    import type { HTMLButtonAttributes } from 'svelte/elements';

    interface Props extends HTMLButtonAttributes {
        variant?: 'primary' | 'secondary' | 'ghost' | 'danger';
        size?: 'sm' | 'md' | 'lg';
        loading?: boolean;
        fullWidth?: boolean;
        children: Snippet;
    }

    let {
        variant = 'primary',
        size = 'md',
        loading = false,
        fullWidth = false,
        disabled = false,
        type = 'button',
        class: className = '',
        children,
        ...rest
    }: Props = $props();

    const variantClasses: Record<NonNullable<Props['variant']>, string> = {
        primary: 'bg-primary text-primary-ink hover:bg-primary-hover active:scale-[0.985] disabled:opacity-55',
        secondary:
            'border border-line bg-surface text-ink hover:border-line-strong hover:bg-surface-subtle/60 active:scale-[0.985] disabled:opacity-55',
        ghost: 'bg-transparent text-ink hover:bg-surface-subtle active:scale-[0.985] disabled:opacity-50',
        danger: 'bg-danger text-white hover:opacity-92 active:scale-[0.985] disabled:opacity-55',
    };

    const sizeClasses: Record<NonNullable<Props['size']>, string> = {
        sm: 'h-9 px-3.5 text-[13px] rounded-[10px] gap-1.5',
        md: 'h-11 px-4.5 text-[15px] rounded-xl gap-2',
        lg: 'h-12 px-5 text-[15px] rounded-xl gap-2',
    };

    const isDisabled = $derived(disabled || loading);
</script>

<button
    {type}
    disabled={isDisabled}
    aria-busy={loading}
    class="focus-visible:outline-accent inline-flex cursor-pointer items-center justify-center font-medium tracking-[-0.01em] transition-[background-color,border-color,color,transform,opacity] duration-150 ease-out focus-visible:outline-2 focus-visible:outline-offset-2 disabled:cursor-not-allowed {variantClasses[
        variant
    ]} {sizeClasses[size]} {fullWidth ? 'w-full' : ''} {className}"
    {...rest}
>
    {#if loading}
        <svg viewBox="0 0 20 20" fill="none" aria-hidden="true" class="h-4 w-4 shrink-0 animate-spin">
            <circle cx="10" cy="10" r="7.5" stroke="currentColor" stroke-opacity="0.28" stroke-width="2" />
            <path d="M17.5 10A7.5 7.5 0 0 0 10 2.5" stroke="currentColor" stroke-width="2" stroke-linecap="round" />
        </svg>
    {/if}
    {@render children()}
</button>
