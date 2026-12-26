<script lang="ts">
    import type { Snippet } from 'svelte';
    import type { HTMLInputAttributes } from 'svelte/elements';

    import Input from './Input.svelte';

    interface Props extends Omit<HTMLInputAttributes, 'type'> {
        id: string;
        label?: string;
        error?: string;
        hint?: string;
        labelTrailing?: Snippet;
    }

    let { value = $bindable(''), ...rest }: Props = $props();

    let visible = $state(false);
</script>

<Input type={visible ? 'text' : 'password'} bind:value {...rest}>
    {#snippet trailing()}
        <button
            type="button"
            onclick={() => (visible = !visible)}
            aria-label={visible ? 'Hide password' : 'Show password'}
            aria-pressed={visible}
            class="text-ink-muted hover:bg-surface-subtle hover:text-ink focus-visible:outline-accent inline-flex h-8 w-8 cursor-pointer items-center justify-center rounded-lg transition-colors duration-150 focus-visible:outline-2 focus-visible:outline-offset-0"
        >
            {#if visible}
                <svg viewBox="0 0 24 24" fill="none" aria-hidden="true" class="h-[18px] w-[18px]">
                    <path
                        d="M3 3L21 21M10.58 10.58A2 2 0 0 0 13.42 13.42M9.88 5.08A10.94 10.94 0 0 1 12 4.88C16.8 4.88 20.5 8.5 21.8 12C21.35 13.21 20.58 14.48 19.55 15.62M6.71 6.71C4.73 8.07 3.19 10.02 2.2 12C3.5 15.5 7.2 19.12 12 19.12C13.79 19.12 15.46 18.61 16.92 17.75"
                        stroke="currentColor"
                        stroke-width="1.75"
                        stroke-linecap="round"
                        stroke-linejoin="round"
                    />
                </svg>
            {:else}
                <svg viewBox="0 0 24 24" fill="none" aria-hidden="true" class="h-[18px] w-[18px]">
                    <path
                        d="M2.2 12C3.5 8.5 7.2 4.88 12 4.88C16.8 4.88 20.5 8.5 21.8 12C20.5 15.5 16.8 19.12 12 19.12C7.2 19.12 3.5 15.5 2.2 12Z"
                        stroke="currentColor"
                        stroke-width="1.75"
                        stroke-linejoin="round"
                    />
                    <circle cx="12" cy="12" r="3" stroke="currentColor" stroke-width="1.75" />
                </svg>
            {/if}
        </button>
    {/snippet}
</Input>
