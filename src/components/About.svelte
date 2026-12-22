<script lang="ts">
  import { ArrowUpRight, Code, Package } from '@lucide/svelte';
  import icon from '../../Support/AppIcon.svg';
  import { actions, t } from '../lib/app.svelte';
  import type { State } from '../lib/types';

  const { state }: { state: State } = $props();
  const LINKS = [
    { link: 'github', text: 'github', icon: Code },
    { link: 'sourceforge', text: 'sourceForge', icon: Package },
  ] as const;
</script>

<div class="intro">
  <img src={icon} alt="" width="112" height="112" draggable="false" />
  <h2>{t('appName')}</h2>
  <p>{t('tagline')}</p>
  <p class="muted">{t('version')} {state.version}</p>
</div>

<section class="group">
  <h2>{t('sourceCode')}</h2>
  <div class="card">
    {#each LINKS as { link, text, icon: Icon } (link)}
      <button class="line" onclick={() => void actions.open(link)}><Icon size={16} /><span>{t(text)}</span><ArrowUpRight size={15} /></button>
    {/each}
  </div>
</section>

<p class="promise muted">{t('promise')}</p>

<style>
  .intro { text-align: center; padding-top: 14px; }
  .intro h2 { font-size: 22px; font-weight: 650; letter-spacing: -0.01em; margin: 6px 0 2px; }
  .line { width: 100%; justify-content: flex-start; gap: 12px; text-align: left; }
  .line:first-child { border-radius: 11px 11px 0 0; }
  .line:last-child { border-radius: 0 0 11px 11px; }
  .line:hover { background: var(--raised); }
  .line span { flex: 1; }
  .line :global(svg) { color: var(--muted); }
  .promise { margin-top: 22px; font-size: 12px; text-align: center; }
</style>
