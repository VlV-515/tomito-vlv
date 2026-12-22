import { describe as group, expect, it } from 'vitest';
import { clock, describe, nextTab, palette, parseNumber, phaseColor, remaining, translate, untilNextSecond } from './logic';
import texts from './texts.json';
import type { Timer } from './types';

const timer = (change: Partial<Timer> = {}): Timer => ({
  phase: 'session',
  running: false,
  started: false,
  remainingMs: 1_500_000,
  totalMs: 1_500_000,
  completed: 0,
  ...change,
});

group('texts', () => {
  it('exist in both languages', () => {
    expect(Object.keys(texts.spanish).sort()).toEqual(Object.keys(texts.english).sort());
    expect(translate('spanish', 'resume')).toBe('Reanudar');
  });
});

group('palette', () => {
  it('follows macOS only when asked', () => {
    expect(palette('system', true)).toBe('light');
    expect(palette('system', false)).toBe('dark');
    expect(palette('dark', true)).toBe('dark');
    expect(palette('light', false)).toBe('light');
  });
});

group('phaseColor', () => {
  it('changes with the accent only in the session', () => {
    expect(phaseColor('session', 'forest')).toBe('forest');
    expect(phaseColor('shortBreak', 'forest')).toBe('shortBreak');
  });
});

group('countdown', () => {
  it('shows minutes and seconds', () => {
    expect(clock(65)).toBe('01:05');
    expect(clock(10_800)).toBe('180:00');
  });
  it('only advances while running, and never goes under zero', () => {
    expect(remaining(timer(), 5000)).toBe(1_500_000);
    expect(remaining(timer({ running: true }), 5000)).toBe(1_495_000);
    expect(remaining(timer({ running: true }), 9_999_999)).toBe(0);
  });
  it('wakes up right after each second', () => {
    expect(untilNextSecond(1_500_000)).toBe(1002);
    expect(untilNextSecond(1_499_250)).toBe(252);
  });
});

group('describe', () => {
  it('tells start from resume', () => {
    expect(describe(timer()).button).toBe('start');
    expect(describe(timer({ started: true })).button).toBe('resume');
    expect(describe(timer({ started: true, running: true })).button).toBe('pause');
  });
});

group('parseNumber', () => {
  it('accepts numbers and rejects the rest', () => {
    expect(parseNumber(' 25 ')).toBe(25);
    expect(parseNumber('4,6')).toBe(5);
    for (const bad of ['', '  ', 'five', 'Infinity']) expect(parseNumber(bad)).toBeNull();
  });
});

group('nextTab', () => {
  it('wraps around and ignores other keys', () => {
    const tabs = ['a', 'b', 'c'];
    expect(nextTab(tabs, 'c', 'ArrowDown')).toBe('a');
    expect(nextTab(tabs, 'a', 'ArrowUp')).toBe('c');
    expect(nextTab(tabs, 'a', 'Enter')).toBeNull();
  });
});
