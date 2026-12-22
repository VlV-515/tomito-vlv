# SourceForge mirror

SourceForge is a secondary mirror. It must hold the exact ZIP and checksum of the GitHub release, not another build.

```bash
./scripts/prepare-sourceforge-release.sh
```

This leaves three files in `dist/sourceforge/v2.0.0/`: the ZIP, its checksum, and the release notes.

1. Open the [project files](https://sourceforge.net/projects/tomito-vlv/files/) and create the `v2.0.0` folder.
2. Upload the three files.
3. In the details of the ZIP, make it the default download for Mac.
4. Download the ZIP again and compare its checksum.

## Project page

- **Summary** (70 characters at most): Calm, private Pomodoro timer for macOS, in your menu bar
- **Description** (1000 characters at most):

> Tomito vlv is a calm Pomodoro timer for macOS. Start a session, focus, and take a break when the ring is empty. The time left and every control are also in the menu bar, so the window can stay closed.
>
> Set the length of sessions, short breaks, and long breaks, and choose whether each phase starts on its own. Tomito can keep your Mac awake while the timer runs, pause when the Mac sleeps, and hide its window until the phase ends.
>
> It has dark, light, and system themes, two accent colors, and English and Spanish. There are no accounts, ads, analytics, or network connections: your preferences stay on your Mac.
>
> Version 2 is written in Rust, with Tauri and Svelte. It needs macOS 13 or newer; the download is for Macs with Apple silicon. The app is ad-hoc signed and not notarized by Apple.

- **Features**: session, short break, and long break timer; controls and time left in the menu bar; keeps the Mac awake while the timer runs; notifications; dark, light, and system themes; English and Spanish; no accounts, analytics, or network
- **Category**: Time Tracking, or the closest one under Office/Business
- **Icon**: `Support/AppIcon.png`
- **Screenshots** (6 at most): `timer-dark`, `timer-light`, `break-dark`, `long-break-light`, `preferences-dark`, and `preferences-light`, from `docs/images`
