<script lang="ts">
  import { actions, t } from '../lib/app.svelte';
  import type { Accent, Language, State, Theme } from '../lib/types';
  import Segments from './Segments.svelte';

  const { state }: { state: State } = $props();
  const languages: { value: Language; text: string }[] = [
    { value: 'english', text: '🇺🇸 English' },
    { value: 'spanish', text: '🇲🇽 Español' },
  ];
  const themes: { value: Theme; text: string }[] = $derived([
    { value: 'dark', text: t('dark') },
    { value: 'light', text: t('light') },
    { value: 'system', text: t('system') },
  ]);
  const accents: { value: Accent; text: string }[] = $derived([
    { value: 'tomato', text: t('tomato') },
    { value: 'forest', text: t('forest') },
  ]);
</script>

<div class="card">
  <div class="line">{t('languageTitle')}<Segments name="language" label={t('languageTitle')} value={state.language} options={languages} onselect={actions.language} /></div>
  <div class="line">{t('theme')}<Segments name="theme" label={t('theme')} value={state.theme} options={themes} onselect={actions.theme} /></div>
  <div class="line">{t('accent')}<Segments name="accent" label={t('accent')} value={state.accent} options={accents} onselect={actions.accent} dots /></div>
</div>

<style>
  .card { margin-top: 22px; }
</style>
