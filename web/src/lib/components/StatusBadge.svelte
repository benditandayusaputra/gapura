<script lang="ts">
  import { Check, KeyRound, Eye, X } from '@lucide/svelte';
  import { STATUS, type Decision } from '$lib/status';
  let { decision, compact = false }: { decision: Decision; compact?: boolean } = $props();
  const icons = { allow: Check, step_up: KeyRound, read_only: Eye, deny: X };
  const Icon = $derived(icons[decision]);
</script>

<span class="badge" class:compact style="--c: var({STATUS[decision].token})">
  <Icon size={compact ? 13 : 14} strokeWidth={1.5} aria-hidden="true" />
  <span>{STATUS[decision].word}</span>
</span>

<style>
  .badge {
    display: inline-flex;
    align-items: center;
    gap: var(--sp-1);
    padding: 0 var(--sp-2);
    border: var(--line) solid var(--c);
    border-radius: var(--radius-badge);
    color: var(--c);
    font-size: var(--t-dense);
    line-height: var(--lh-dense);
    font-weight: var(--w-strong);
    white-space: nowrap;
  }
  .compact {
    padding: 0 var(--sp-1);
    font-size: var(--t-meta);
    line-height: var(--lh-meta);
  }
</style>
