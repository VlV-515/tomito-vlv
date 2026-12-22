# Architecture

The bundle has two programs:

| | `Tomito-vlv` | `windows` |
| --- | --- | --- |
| Runs | Always | Only while a window is open |
| Has | Timer, menu bar, notifications, sleep | Timer window and Preferences |
| Made with | Rust and AppKit, through `objc2` | Rust, Tauri 2, and Svelte 5 |

A web view takes much more memory than the timer. In its own process, macOS takes all of it back when the last window closes.

## How they talk

`Tomito-vlv` starts `windows` and they write JSON lines to each other through pipes; `crates/core/src/link.rs` has the messages. If either pipe closes, the windows close too.

- The background process owns the timer. The window receives the state when something changes and counts the seconds on its own.
- The windows process is the only one that writes preferences. Then it says `settingsChanged`, and the background process reads them again.

`Tomito-vlv` must register with macOS before it starts `windows`. Both share a bundle ID, and the first to register is the one that macOS opens again.

## Timer

`crates/core/src/timer.rs` has the rules, without clocks or macOS calls: each function receives the current time. A running phase saves when it ends, so late ticks never add up. The clock is `CLOCK_MONOTONIC`, which also advances during sleep and ignores changes of the date.

## Folders

| Folder | Contents |
| --- | --- |
| `crates/core` | Timer, preferences, texts, and messages, without `unsafe` |
| `crates/macos` | User defaults |
| `crates/agent` | The background process |
| `src-tauri`, `src` | The windows, in Tauri and Svelte |
| `Support` | Icon sources; `scripts/generate-app-icon.py` renders them |
| `legacy/swift` | Version 1.1.0, the last one in Swift |

`src/lib/texts.json` comes from `crates/core/src/localization.rs`:

```bash
cargo run -p tomito-core --example texts > src/lib/texts.json
```

## Same behavior as version 1

The bundle ID, preference names, and values are the same. `./scripts/parity.sh` compiles the original Swift timer and compares it with the Rust one, step by step, over random sequences. It leaves out the bugs that version 2 fixes on purpose, and shows them apart.
