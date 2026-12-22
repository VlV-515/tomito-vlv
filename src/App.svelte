<script lang="ts">
  import { app } from './lib/app.svelte';
  import Preferences from './components/Preferences.svelte';
  import Timer from './components/Timer.svelte';
</script>

{#if app.state}
  {#if app.page === 'timer'}<Timer state={app.state} />{:else}<Preferences state={app.state} />{/if}
{:else if app.error}
  <p class="failure" role="alert">{app.error}</p>
{/if}

<style>
  .failure { padding: 60px 24px; color: var(--danger); }
</style>
