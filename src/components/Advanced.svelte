<script lang="ts">
  import { t } from '../lib/app.svelte';
  import type { State } from '../lib/types';
  import Switch from './Switch.svelte';

  const { state }: { state: State } = $props();
</script>

<section class="group">
  <h2>{t('sleep')}</h2>
  <div class="card">
    <Switch key="keepMacAwake" label={t('keepAwake')} hint={t('keepAwakeHint')} on={state.toggles.keepMacAwake} />
    <Switch key="pauseOnSleep" label={t('pauseOnSleep')} on={state.toggles.pauseOnSleep} />
    <Switch key="resumeOnWake" label={t('resumeOnWake')} on={state.toggles.resumeOnWake} />
  </div>
</section>

<section class="group">
  <h2>{t('window')}</h2>
  <div class="card">
    <Switch key="hideWhenRunning" label={t('hideWhenRunning')} on={state.toggles.hideWhenRunning} />
    <Switch key="showWhenFinished" label={t('showWhenFinished')} on={state.toggles.showWhenFinished} />
    <Switch key="keepWindowFront" label={t('keepFront')} on={state.toggles.keepWindowFront} />
  </div>
</section>
