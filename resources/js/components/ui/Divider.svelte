<script lang="ts">
    interface Props {
        label?: string;
        class?: string;
    }

    let { label, class: className = '' }: Props = $props();
</script>

{#if label}
    <div class="text-ink-muted flex items-center gap-3 text-[12px] {className}" role="separator">
        <span class="bg-line h-px flex-1"></span>
        <span>{label}</span>
        <span class="bg-line h-px flex-1"></span>
    </div>
{:else}
    <hr class="border-line border-t {className}" />
{/if}
