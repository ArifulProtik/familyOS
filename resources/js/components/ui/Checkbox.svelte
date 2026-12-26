<script lang="ts">
    import type { HTMLInputAttributes } from 'svelte/elements';

    interface Props extends Omit<HTMLInputAttributes, 'type' | 'checked'> {
        id: string;
        label: string;
        checked?: boolean;
    }

    let { id, label, checked = $bindable(false), class: className = '', ...rest }: Props = $props();
</script>

<label
    for={id}
    class="text-ink-muted hover:text-ink inline-flex cursor-pointer items-center gap-2.5 text-[14px] transition-colors select-none {className}"
>
    <span class="relative inline-flex h-[18px] w-[18px] shrink-0 items-center justify-center">
        <input {id} type="checkbox" bind:checked class="peer sr-only" {...rest} />
        <span
            aria-hidden="true"
            class="border-line bg-surface peer-checked:border-accent peer-checked:bg-accent peer-hover:border-line-strong peer-checked:peer-hover:bg-accent-hover h-[18px] w-[18px] rounded-[6px] border transition-[background-color,border-color,box-shadow] duration-150 peer-focus-visible:shadow-[0_0_0_3px_var(--cupcake-accent-ring)]"
        ></span>
        <svg
            viewBox="0 0 14 14"
            fill="none"
            aria-hidden="true"
            class="text-accent-ink pointer-events-none absolute h-3 w-3 opacity-0 transition-opacity duration-150 peer-checked:opacity-100"
        >
            <path
                d="M3 7.25L5.7 10L11 4.25"
                stroke="currentColor"
                stroke-width="2"
                stroke-linecap="round"
                stroke-linejoin="round"
            />
        </svg>
    </span>
    <span>{label}</span>
</label>
