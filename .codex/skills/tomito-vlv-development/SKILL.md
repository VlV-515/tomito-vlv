---
name: tomito-vlv-development
description: Build, change, package, or validate the macOS Pomodoro app Tomito vlv. Use for timer rules, menu-bar controls, the Tauri and Svelte windows, preferences, English/Spanish copy, sleep prevention, app icons, or macOS release packaging in this repository.
---

# Tomito vlv development

Read `AGENTS.md`, `docs/architecture.md`, and `design-system/tomito-vlv/MASTER.md` before changing code.

1. Inspect the current diff. Preserve user changes outside the request.
2. Change timer rules in `crates/core/src/timer.rs`, preferences in `settings.rs`, and texts in `localization.rs`.
3. Change the menu bar, notifications, and sleep in `crates/agent`; windows in `src-tauri` and `src`.
4. Run the commands in `AGENTS.md`.
5. If packaging changes, read `references/packaging.md`, package, and verify the bundle.
6. Commit focused validated stages. Do not push or publish without explicit approval.

Build success does not prove visual behavior. When requested, check start, pause, and skip; menu-bar actions; both languages; saved preferences; sleep prevention; closing and opening windows; and the About links.
