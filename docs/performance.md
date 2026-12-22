# Performance

Swift 1.1.0 and Rust 2.0.0, both release builds, measured in alternation on December 22, 2026 on an Apple silicon Mac with macOS 27 and one 1920 x 1080 display.

| | Swift 1.1.0 | Rust 2.0.0 | Better |
| --- | ---: | ---: | :-: |
| Memory, window closed and timer running | 35 MB | 14 MB | Rust, 60% less |
| CPU, window closed and timer running | 1.9% | 1.7% | Similar |
| CPU, window open and timer running | 3.1% | 2.6% | Rust, 15% less |
| CPU, waiting | almost none | almost none | Similar |
| Memory, window open and timer running | 31 MB | 96 MB | Swift |
| Memory, window open and waiting | 26 MB | 90 MB | Swift |
| Time until the window shows | 240 ms | 317 ms | Swift |
| `⌘↩` until the timer starts | 2 ms | 5 ms | Swift, but not noticeable |
| App size | 3.6 MB | 8.7 MB | Swift |

The Rust version is lighter where it spends most of its time: in the menu bar, with the window closed. The window is a web view, and that explains the larger app and the extra memory while it is open. It runs in its own process, so closing it gives that memory back.

Most of the CPU goes to macOS, which draws the menu bar item again each time the clock changes.

## Method

- Memory is the physical footprint of the app and its WebKit helpers. CPU is a share of one core, over 6 seconds.
- Memory and CPU with the timer running: median of 3 rounds for each version. Memory while waiting: 4 rounds.
- Start: median of 12 starts for each version, from the request to open the app until macOS shows the window. Files were already in the disk cache.
- `⌘↩`: median of 30 real key events for each version, until the app asks macOS to stay awake.
- Rust uses about 0.3% of CPU in the first seconds after its window opens, and almost nothing after about 15 seconds.
- Not measured: battery use, Intel Macs, and other versions of macOS.
