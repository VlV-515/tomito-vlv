# Tomito vlv visual system

Calm and minimal: one ring, one time, one main button. The colors are the Ayu palette, shared with Nexus, Paste, and Screen size. The tokens live in `src/app.css`; components read only those.

## Color

| Token | Dark | Light | Use |
| --- | --- | --- | --- |
| `--bg` | `#0b0e14` | `#fcfcfc` | Window |
| `--panel` | `#0f131a` | `#f3f4f5` | Cards, sidebar, footer |
| `--raised` | `#171c26` | `#e6e9ec` | Secondary buttons, selection |
| `--line` | `#252c38` | `#d5d9dd` | Borders |
| `--ink` | `#c8c6bf` | `#3f454b` | Text |
| `--muted` | `#8d95a1` | `#626a72` | Secondary text |
| `--accent` | `#e6b450` | `#f2ae49` | Switches and focus |

Each phase sets `--phase`, for the ring, the main button, and the badge:

| Phase | Token |
| --- | --- |
| Session, tomato | `--removed` |
| Session, forest | `--added` |
| Short break | `--modified` |
| Long break | `--accent-ink` |

Color never stands alone: the badge always names the phase. If a background token changes, change `background` in `src-tauri/src/window.rs` too, so windows do not flash.

## Type and space

- System font. The time uses tabular digits and a light weight.
- Space in steps of 4 points.

## Controls

- One filled button per window; the others are outlined.
- Icons from Lucide. Icon-only buttons have a name and a tooltip.
- Focus is always visible.
- Motion only shows time passing or a change of state, and respects Reduce Motion.

## Windows

- Timer: 440 x 580, and at least 360 x 500. Preferences: 720 x 540, fixed.
- The title bar is transparent, with the native window buttons.

## Icon

A tomato as a clock face, with a leaf. The slice cut out is the break: amber for the long one, blue for the short one. The menu bar version is one color and must read at 16 points.
