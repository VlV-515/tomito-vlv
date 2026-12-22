<div align="center">

<img src="Support/AppIcon.png" width="148" alt="Tomito vlv icon: a tomato drawn as a clock face, with one slice cut out in amber and blue">

# Tomito vlv

**One tomato at a time.**

A calm Pomodoro timer for your Mac.<br>
Free, open source, and private.

[**Download v2.0.0**](https://github.com/VlV-515/tomito-vlv/releases/tag/v2.0.0) · [Install](#install) · [Features](#features) · [What's new](.github/release-notes/v2.0.0.md) · [SourceForge](https://sourceforge.net/projects/tomito-vlv/)

<img alt="Version 2.0.0" src="https://img.shields.io/badge/version-2.0.0-E6B450?style=flat-square&labelColor=0B0E14">
<img alt="macOS 13 or newer" src="https://img.shields.io/badge/macOS-13%2B-73B8FF?style=flat-square&logo=apple&logoColor=white&labelColor=0B0E14">
<img alt="Built with Rust and Tauri 2" src="https://img.shields.io/badge/Rust-Tauri%202-F26D78?style=flat-square&logo=rust&logoColor=white&labelColor=0B0E14">
<img alt="MIT license" src="https://img.shields.io/badge/license-MIT-7FD962?style=flat-square&labelColor=0B0E14">

<img src="docs/images/demo.png" width="380" alt="The ring empties during a session, turns blue for a short break, and amber for a long break">

</div>

## Features

- **Sessions and breaks.** Set each length, and how often the long break comes. Each phase has its own color.
- **In the menu bar.** The time left, and every control, without opening the window.
- **Keeps your Mac awake** while the timer runs, if you want. It can also pause when the Mac sleeps and go on when it wakes.
- **On time.** It follows the clock, so a busy Mac never makes a session longer.
- **Out of the way.** The window can hide when you start and come back when the phase ends.
- **Dark, light, or system theme**, with a tomato or forest accent.
- **English and Spanish.**
- **Private.** No account, ads, analytics, or network. Your preferences stay on your Mac.

<p align="center">
  <img src="docs/images/timer-dark.png" width="32%" alt="A session in the dark theme, with 18:42 left">
  <img src="docs/images/timer-light.png" width="32%" alt="The same session in the light theme">
  <img src="docs/images/forest-spanish.png" width="32%" alt="The same session in Spanish, with the forest accent">
</p>
<p align="center">
  <img src="docs/images/preferences-dark.png" width="48%" alt="General preferences in the dark theme">
  <img src="docs/images/preferences-light.png" width="48%" alt="General preferences in the light theme">
</p>

## Shortcuts

They work while a Tomito window is in front.

| Keys | Action |
| :-: | --- |
| `⌘↩` | Start, pause, or resume |
| `⌘→` | Skip to the next phase |
| `⌘⌫` | Restart the phase |
| `⌘,` | Preferences |
| `⌘W` | Close the window. The timer goes on in the menu bar |
| `⌘Q` | Quit |

## Install

1. Download `Tomito-vlv-2.0.0-macos-arm64-unsigned.zip` and its `.sha256` file from the [2.0.0 release](https://github.com/VlV-515/tomito-vlv/releases/tag/v2.0.0) or from [SourceForge](https://sourceforge.net/projects/tomito-vlv/files/).
2. Optional: check the download from its folder.

   ```bash
   shasum -a 256 -c Tomito-vlv-2.0.0-macos-arm64-unsigned.zip.sha256
   ```

3. Unzip it and move `Tomito vlv.app` to `/Applications`.
4. Open it. The app is ad-hoc signed and not notarized by Apple, so macOS may stop the first launch. If it does, go to **System Settings > Privacy & Security** and choose **Open Anyway**.

The download is for Macs with Apple silicon. On an Intel Mac, build it from source. Version 2 keeps the preferences of version 1.

### Build from source

You need macOS 13, Rust 1.88, Node.js 22, or newer, and the Xcode Command Line Tools.

```bash
git clone https://github.com/VlV-515/tomito-vlv.git
cd tomito-vlv
./scripts/package-app.sh
```

The app is left in `dist/Tomito vlv.app`.

## Performance

With its window closed, the app is one small native process that uses about 14 MB, instead of 35 MB in version 1. The window runs apart, so closing it gives all its memory back. [See the measurements](docs/performance.md), including what got heavier since the Swift version.

## What it does not do

No history, statistics, widgets, sounds, global shortcuts, or scripting, and that is on purpose.

## Development

```bash
npm ci
npm run check && npm test
cargo test --workspace
./scripts/package-app.sh
```

[Documentation](docs/README.md) · [Architecture](docs/architecture.md) · [Contributor guide](AGENTS.md)

## License

[MIT](LICENSE). Use it, study it, fork it, and make it yours.
