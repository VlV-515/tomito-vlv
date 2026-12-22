<script lang="ts">
  import { t } from '../lib/app.svelte';
  import type { State } from '../lib/types';
  import NumberField from './NumberField.svelte';
  import Switch from './Switch.svelte';

  const { state }: { state: State } = $props();
</script>

<section class="group">
  <h2>{t('durations')}</h2>
  <div class="card">
    <NumberField key="sessionMinutes" label={t('sessionDuration')} unit={t('minutes')} value={state.quantities.sessionMinutes} />
    <NumberField key="shortBreakMinutes" label={t('shortBreak')} unit={t('minutes')} value={state.quantities.shortBreakMinutes} />
    <NumberField key="longBreakMinutes" label={t('longBreak')} unit={t('minutes')} value={state.quantities.longBreakMinutes} />
    <NumberField key="longBreakEvery" label={t('longBreakEvery')} unit={t('sessions')} value={state.quantities.longBreakEvery} />
  </div>
</section>

<section class="group">
  <h2>{t('cycle')}</h2>
  <div class="card">
    <Switch key="autoStartSession" label={t('autoSession')} on={state.toggles.autoStartSession} />
    <Switch key="autoStartBreak" label={t('autoBreak')} on={state.toggles.autoStartBreak} />
    <Switch key="breaksEnabled" label={t('breaks')} on={state.toggles.breaksEnabled} />
  </div>
</section>
