<script lang="ts">
  import { CircleCheck, Info, Pause, Play, RotateCcw, Settings, SkipForward, Square } from '@lucide/svelte';
  import { actions, app, t } from '../lib/app.svelte';
  import { clock, describe, phaseColor, remaining, untilNextSecond } from '../lib/logic';
  import type { State } from '../lib/types';
  import Ring from './Ring.svelte';

  const { state: current }: { state: State } = $props();
  const timer = $derived(current.timer);
  const words = $derived(describe(timer));

  let now = $state(performance.now());
  const left = $derived(remaining(timer, Math.max(0, now - app.received)));
  const time = $derived(clock(Math.ceil(left / 1000)));

  // One timeout per second, right after the number changes. Nothing runs while paused.
  $effect(() => {
    now = Math.max(performance.now(), app.received);
    if (!timer.running) return;
    let wait: number;
    const tick = () => {
      now = performance.now();
      wait = setTimeout(tick, untilNextSecond(remaining(timer, now - app.received)));
    };
    tick();
    return () => clearTimeout(wait);
  });

  const SECONDARY = [
    { action: 'stop', icon: Square },
    { action: 'restart', icon: RotateCcw },
    { action: 'skip', icon: SkipForward },
  ] as const;
</script>

<div class="timer" data-phase={phaseColor(timer.phase, current.accent)} data-tauri-drag-region>
  <header data-tauri-drag-region>
    <p class="phase"><span class="dot"></span>{t(timer.phase)}</p>
  </header>

  <main data-tauri-drag-region>
    <Ring share={left / timer.totalMs} label={t(timer.phase)} value="{time}, {t(words.status)}" />
    <div class={["face", { long: time.length > 5 }]} aria-hidden="true">
      <p class="time">{time}</p>
      <p class="status">{t(words.status)}</p>
    </div>
  </main>

  <div class="controls">
    <button class="start" title="{t(words.button)} (⌘↩)" onclick={() => void actions.act('toggle')}>
      {#if timer.running}<Pause size={18} fill="currentColor" />{:else}<Play size={18} fill="currentColor" />{/if}
      {t(words.button)}
    </button>
    <div class="secondary">
      {#each SECONDARY as { action, icon: Icon } (action)}
        <button class="button" onclick={() => void actions.act(action)}><Icon size={14} />{t(action)}</button>
      {/each}
    </div>
  </div>

  <footer>
    <p><CircleCheck size={15} />{t('sessionCount')}: <strong>{timer.completed}</strong></p>
    <button class="icon-button" title="{t('settings')} (⌘,)" aria-label={t('settings')} onclick={() => void actions.show('preferences')}><Settings size={17} /></button>
    <button class="icon-button" title={t('aboutTitle')} aria-label={t('aboutTitle')} onclick={() => void actions.show('about')}><Info size={17} /></button>
  </footer>
  {#if app.error}<p class="error" role="alert">{app.error}</p>{/if}
</div>

<style>
  .timer {
    display: flex;
    flex-direction: column;
    height: 100%;
    background: radial-gradient(circle at 50% 44%, color-mix(in srgb, var(--phase) 9%, transparent), transparent 62%);
  }
  /* The window buttons of macOS sit at the left. */
  header { display: flex; justify-content: center; padding: 16px 84px 0; }
  .phase { display: flex; align-items: center; gap: 8px; height: 28px; padding: 0 13px; border: 1px solid var(--line); border-radius: 14px; background: var(--panel); font-weight: 600; }
  .dot { width: 8px; height: 8px; border-radius: 50%; background: var(--phase); }

  main { flex: 1; min-height: 0; display: grid; place-items: center; container-type: size; }
  main > :global(*) { grid-area: 1 / 1; }
  .face { text-align: center; pointer-events: none; }
  .time { font-size: min(21cqw, 24cqh); font-weight: 300; line-height: 1; letter-spacing: -0.045em; font-variant-numeric: tabular-nums; }
  .long .time { font-size: min(17cqw, 19cqh); }
  .status { margin-top: 10px; color: var(--muted); font-size: 14px; }

  .controls { display: grid; justify-items: center; gap: 14px; padding: 4px 24px 22px; }
  .start { display: flex; align-items: center; justify-content: center; gap: 9px; min-width: 188px; height: 46px; padding: 0 26px; border-radius: 23px; background: var(--phase); color: var(--on-phase); font-size: 15px; font-weight: 650; }
  .start:hover { filter: brightness(1.07); }
  .start:active { filter: brightness(0.92); }
  .secondary { display: flex; gap: 8px; }

  footer { display: flex; align-items: center; gap: 2px; padding: 9px 12px 9px 18px; border-top: 1px solid var(--line); background: var(--panel); color: var(--muted); }
  footer p { flex: 1; display: flex; align-items: center; gap: 7px; }
  strong { color: var(--ink); font-variant-numeric: tabular-nums; }
  .error { padding: 8px 18px; color: var(--danger); }
</style>
