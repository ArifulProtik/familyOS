<script lang="ts">
    import type { Snippet } from 'svelte';

    interface Props {
        variant?: 'elevated' | 'glass' | 'subtle';
        class?: string;
        children: Snippet;
    }

    let { variant = 'elevated', class: className = '', children }: Props = $props();

    const variantClasses: Record<NonNullable<Props['variant']>, string> = {
        elevated: 'bg-surface shadow-card',
        glass: 'border border-glass-line bg-glass backdrop-blur-xl',
        subtle: 'bg-surface-subtle',
    };
</script>

<div class="rounded-2xl {variantClasses[variant]} {className}">
    {@render children()}
</div>
