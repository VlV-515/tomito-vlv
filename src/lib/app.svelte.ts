/** State of the window. Rust owns it: actions ask for a change and the new state comes back. */
import { invoke, isTauri } from '@tauri-apps/api/core';
import { getCurrentWebviewWindow } from '@tauri-apps/api/webviewWindow';
import { palette, translate, type TextKey } from './logic';
import type { Accent, Action, Language, LinkName, Page, QuantityKey, State, Theme, ToggleKey } from './types';

/** Only in the browser of `npm run dev`; a release does not include it. */
const DEMO = import.meta.env.DEV && !isTauri();

const asPage = (name: string): Page => (name === 'preferences' || name === 'about' ? name : 'timer');

export const app = $state<{ state: State | null; received: number; page: Page; error: string }>({
  state: null,
  /** When the state arrived, by `performance.now()`. The countdown starts there. */
  received: 0,
  page: asPage(location.hash.slice(1)),
  error: '',
});

export const t = (key: TextKey): string => translate(app.state?.language ?? 'english', key);

async function call(command: string, args?: Record<string, unknown>): Promise<unknown> {
  try {
    const result = DEMO ? await (await import('./demo')).demo.invoke(command, args) : await invoke(command, args);
    app.error = '';
    return result;
  } catch (error) {
    app.error = String(error);
  }
}

function receive(state: State) {
  app.received = performance.now();
  app.state = state;
}

async function refresh() {
  const state = (await call('state')) as State | undefined;
  if (state) receive(state);
}

export const actions = {
  act: (action: Action) => call('act', { action }),
  toggle: (key: ToggleKey, on: boolean) => call('set_toggle', { key, on }),
  quantity: (key: QuantityKey, value: number) => call('set_quantity', { key, value }),
  language: (language: Language) => call('set_language', { language }),
  theme: (theme: Theme) => call('set_theme', { theme }),
  accent: (accent: Accent) => call('set_accent', { accent }),
  show: (page: Page) => call('show', { page }),
  open: (link: LinkName) => call('open_link', { link }),
};

/** Connects the window. */
export async function start() {
  const light = matchMedia('(prefers-color-scheme: light)');
  const paint = () => (document.documentElement.dataset.theme = palette(app.state?.theme ?? 'system', light.matches));
  $effect.root(() => {
    $effect(() => {
      paint();
      document.documentElement.lang = app.state?.language === 'spanish' ? 'es' : 'en';
    });
  });
  light.addEventListener('change', paint);
  // WebKit stops the clock of a covered window.
  document.addEventListener('visibilitychange', () => {
    if (!document.hidden) void refresh();
  });

  if (!DEMO) {
    const window = getCurrentWebviewWindow();
    await window.listen<State>('state', (event) => receive(event.payload));
    await window.listen<string>('page', (event) => (app.page = asPage(event.payload)));
  } else {
    (await import('./demo')).demo.listen(receive);
  }
  await refresh();
}
