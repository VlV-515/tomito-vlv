/** Mirrors `State` in `src-tauri/src/commands.rs`. */
export type Language = 'english' | 'spanish';
export type Theme = 'system' | 'light' | 'dark';
export type Accent = 'tomato' | 'forest';
export type Phase = 'session' | 'shortBreak' | 'longBreak';
export type Action = 'toggle' | 'stop' | 'restart' | 'skip';
export type Page = 'timer' | 'preferences' | 'about';
export type LinkName = 'github' | 'sourceforge';

export type ToggleKey =
  | 'autoStartSession'
  | 'autoStartBreak'
  | 'breaksEnabled'
  | 'keepMacAwake'
  | 'pauseOnSleep'
  | 'resumeOnWake'
  | 'hideWhenRunning'
  | 'showWhenFinished'
  | 'keepWindowFront';

export type QuantityKey = 'sessionMinutes' | 'shortBreakMinutes' | 'longBreakMinutes' | 'longBreakEvery';

export interface Timer {
  phase: Phase;
  running: boolean;
  /** The phase started and did not end, running or not. */
  started: boolean;
  /** Milliseconds left when this state was sent. */
  remainingMs: number;
  totalMs: number;
  completed: number;
}

export interface State {
  language: Language;
  theme: Theme;
  accent: Accent;
  toggles: Record<ToggleKey, boolean>;
  quantities: Record<QuantityKey, number>;
  timer: Timer;
  version: string;
}
