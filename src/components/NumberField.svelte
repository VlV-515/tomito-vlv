<script lang="ts">
  import { actions } from '../lib/app.svelte';
  import { parseNumber } from '../lib/logic';
  import type { QuantityKey } from '../lib/types';

  interface Props {
    key: QuantityKey;
    label: string;
    unit: string;
    value: number;
  }
  const { key, label, unit, value }: Props = $props();
  let input = $state<HTMLInputElement>()!;

  async function save(next: number | null) {
    if (next !== null && next !== value) await actions.quantity(key, next);
    // Rust limits the number, so the field may need to show another one.
    input.value = String(value);
  }

  function onkeydown(event: KeyboardEvent) {
    const step = { ArrowUp: 1, ArrowDown: -1 }[event.key];
    if (event.key === 'Enter' && !event.metaKey) void save(parseNumber(input.value));
    if (event.key === 'Escape') input.value = String(value);
    if (!step) return;
    event.preventDefault();
    void save((parseNumber(input.value) ?? value) + step);
  }
</script>

<label class="line">
  <span>{label}</span>
  <span class="field">
    <input bind:this={input} type="text" inputmode="numeric" autocomplete="off" maxlength="4" {value} {onkeydown} onchange={() => void save(parseNumber(input.value))} />
    <span class="unit">{unit}</span>
  </span>
</label>

<style>
  .field { flex: none; display: flex; align-items: center; gap: 10px; }
  input { width: 56px; height: 28px; padding: 0 9px; border: 1px solid var(--line); border-radius: 7px; background: var(--bg); text-align: right; font-variant-numeric: tabular-nums; -webkit-user-select: text; user-select: text; }
  input:hover { border-color: var(--muted); }
  input:focus-visible { outline-offset: -1px; }
  .unit { width: 56px; color: var(--muted); }
</style>
