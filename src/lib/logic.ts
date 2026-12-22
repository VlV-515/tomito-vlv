/** Rules that need no screen. */
import texts from './texts.json';
import type { Accent, Language, Phase, Theme, Timer } from './types';

export type TextKey = keyof (typeof texts)['english'];

/** Texts come from `crates/core/src/localization.rs`; a Rust test keeps the file in sync. */
export const translate = (language: Language, key: TextKey): string => texts[language][key];

/** The palette to paint: `system` follows macOS. */
export const palette = (theme: Theme, systemIsLight: boolean): 'dark' | 'light' =>
  theme === 'system' ? (systemIsLight ? 'light' : 'dark') : theme;

/** Color of a phase. The breaks never look like the session, whatever its accent. */
export const phaseColor = (phase: Phase, accent: Accent): string => (phase === 'session' ? accent : phase);

/** Seconds as minutes and seconds. Same rule as `clock` in Rust. */
export const clock = (seconds: number): string =>
  `${String(Math.floor(seconds / 60)).padStart(2, '0')}:${String(seconds % 60).padStart(2, '0')}`;

/** Milliseconds left, `elapsed` after the state was received. */
export const remaining = (timer: Timer, elapsed: number): number =>
  timer.running ? Math.max(0, timer.remainingMs - elapsed) : timer.remainingMs;

/** Milliseconds until the shown second changes. */
export const untilNextSecond = (left: number): number => (left % 1000 || 1000) + 2;

/** Texts of the main button and of the line under the clock. */
export function describe(timer: Timer): { button: TextKey; status: TextKey } {
  if (timer.running) return { button: 'pause', status: 'running' };
  return timer.started ? { button: 'resume', status: 'paused' } : { button: 'start', status: 'ready' };
}

/** The number typed in a field, or `null` if it is not one. Rust limits the range. */
export function parseNumber(input: string): number | null {
  const value = Number(input.trim().replace(',', '.'));
  return input.trim() !== '' && Number.isFinite(value) ? Math.round(value) : null;
}

/** The tab that an arrow key leads to, or `null` for other keys. */
export function nextTab<T>(tabs: readonly T[], current: T, key: string): T | null {
  const step = { ArrowDown: 1, ArrowRight: 1, ArrowUp: -1, ArrowLeft: -1 }[key];
  if (!step) return null;
  return tabs[(tabs.indexOf(current) + step + tabs.length) % tabs.length];
}
