/** A fictional app to review the interface in a browser (`npm run dev`). Not part of a release. */
import type { Action, Phase, QuantityKey, State, ToggleKey } from './types';

const query = new URLSearchParams(location.search);
const minutes = (count: number) => count * 60_000;

const state: State = {
  language: 'english',
  theme: 'dark',
  accent: 'tomato',
  toggles: {
    autoStartSession: false,
    autoStartBreak: false,
    breaksEnabled: true,
    keepMacAwake: true,
    pauseOnSleep: true,
    resumeOnWake: false,
    hideWhenRunning: false,
    showWhenFinished: true,
    keepWindowFront: false,
  },
  quantities: { sessionMinutes: 25, shortBreakMinutes: 5, longBreakMinutes: 15, longBreakEvery: 4 },
  timer: { phase: 'session', running: false, started: false, remainingMs: minutes(25), totalMs: minutes(25), completed: 0 },
  version: '0.0.0',
};
// For example `?theme=light&language=spanish#about`.
for (const key of ['language', 'theme', 'accent'] as const) if (query.has(key)) Object.assign(state, { [key]: query.get(key) });

const LENGTH: Record<Phase, QuantityKey> = { session: 'sessionMinutes', shortBreak: 'shortBreakMinutes', longBreak: 'longBreakMinutes' };
let sent = performance.now();
let notify: (state: State) => void = () => {};

function reset(phase: Phase) {
  const totalMs = minutes(state.quantities[LENGTH[phase]]);
  Object.assign(state.timer, { phase, started: false, remainingMs: totalMs, totalMs });
}

const acts: Record<Action, () => void> = {
  toggle: () => Object.assign(state.timer, { running: !state.timer.running, started: true }),
  stop: () => {
    state.timer.running = false;
    reset(state.timer.phase);
  },
  restart: () => reset(state.timer.phase),
  skip: () => {
    state.timer.running = false;
    reset(state.timer.phase === 'session' ? 'shortBreak' : 'session');
  },
};

const commands: Record<string, (args: never) => void> = {
  act: ({ action }: { action: Action }) => acts[action](),
  set_toggle: ({ key, on }: { key: ToggleKey; on: boolean }) => (state.toggles[key] = on),
  set_quantity: ({ key, value }: { key: QuantityKey; value: number }) => (state.quantities[key] = Math.min(Math.max(value, 1), 180)),
  set_language: (args: Pick<State, 'language'>) => Object.assign(state, args),
  set_theme: (args: Pick<State, 'theme'>) => Object.assign(state, args),
  set_accent: (args: Pick<State, 'accent'>) => Object.assign(state, args),
  show: ({ page }: { page: string }) => {
    location.hash = page;
    location.reload();
  },
};

export const demo = {
  async invoke(command: string, args: unknown = {}): Promise<unknown> {
    if (state.timer.running) state.timer.remainingMs -= performance.now() - sent;
    sent = performance.now();
    commands[command]?.(args as never);
    if (command !== 'state') notify(structuredClone(state));
    return structuredClone(state);
  },
  listen(callback: (state: State) => void) {
    notify = callback;
  },
};
