<script lang="ts">
  import { Info, MoonStar, Palette, Timer } from '@lucide/svelte';
  import { app, t } from '../lib/app.svelte';
  import { nextTab } from '../lib/logic';
  import type { State } from '../lib/types';
  import About from './About.svelte';
  import Advanced from './Advanced.svelte';
  import Appearance from './Appearance.svelte';
  import General from './General.svelte';

  const { state: current }: { state: State } = $props();
  const PANES = ['general', 'appearance', 'advanced', 'about'] as const;
  type Pane = (typeof PANES)[number];
  const ICONS = { general: Timer, appearance: Palette, advanced: MoonStar, about: Info };
  const VIEWS = { general: General, appearance: Appearance, advanced: Advanced, about: About };

  let pane = $state<Pane>('general');
  let tabs = $state<HTMLElement>()!;
  const View = $derived(VIEWS[pane]);

  // The menus can ask for About while this window is open.
  $effect(() => {
    if (app.page !== 'about') return;
    pane = 'about';
    app.page = 'preferences';
  });

  function onkeydown(event: KeyboardEvent) {
    const next = nextTab<Pane>(PANES, pane, event.key);
    if (!next || event.metaKey) return;
    event.preventDefault();
    pane = next;
    tabs.querySelectorAll('button')[PANES.indexOf(next)].focus();
  }
</script>

<div class="window">
  <aside data-tauri-drag-region>
    <div class="tabs" role="tablist" aria-orientation="vertical" aria-label={t('settings')} tabindex="-1" bind:this={tabs} {onkeydown}>
      {#each PANES as name (name)}
        {const Icon = ICONS[name]}
        <button id="tab-{name}" role="tab" aria-selected={pane === name} aria-controls="pane" tabindex={pane === name ? 0 : -1} onclick={() => (pane = name)}>
          <Icon size={16} />{t(name)}
        </button>
      {/each}
    </div>
  </aside>
  <main>
    <header data-tauri-drag-region><h1 data-tauri-drag-region>{t(pane)}</h1></header>
    <div id="pane" class="pane" role="tabpanel" aria-labelledby="tab-{pane}">
      {#if app.error}<p class="error" role="alert">{app.error}</p>{/if}
      <View state={current} />
    </div>
  </main>
</div>

<style>
  .window { display: grid; grid-template-columns: 176px minmax(0, 1fr); height: 100%; }
  /* The window buttons of macOS sit on the top of the sidebar. */
  aside { background: var(--panel); border-right: 1px solid var(--line); padding: 52px 10px 14px; }
  .tabs { display: grid; gap: 2px; }
  .tabs button { display: flex; align-items: center; gap: 10px; height: 34px; padding: 0 10px; border-radius: 8px; color: var(--muted); text-align: left; }
  .tabs button:hover { color: var(--ink); }
  .tabs [aria-selected='true'] { background: var(--raised); color: var(--ink); font-weight: 600; }
  .tabs [aria-selected='true'] :global(svg) { color: var(--accent-ink); }
  main { display: flex; flex-direction: column; min-height: 0; }
  header { padding: 20px 24px 0; }
  h1 { font-size: 20px; font-weight: 650; letter-spacing: -0.01em; }
  .pane { flex: 1; overflow-y: auto; padding: 0 24px 24px; }
  .error { color: var(--danger); margin-top: 12px; }
</style>
