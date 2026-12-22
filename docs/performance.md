# Performance

Swift 1.1.0 and Rust 2.0.0, both release builds, measured in alternation on December 22, 2026 on an Apple silicon Mac with macOS 27 and one 1920 x 1080 display.

| | Swift 1.1.0 | Rust 2.0.0 | Better |
| --- | ---: | ---: | :-: |
| Time until the window shows | 240 ms | 317 ms | Swift |
| Memory with the window open, web view included | 26 MB | 90 MB | Swift |
| App size | 3.6 MB | 8.7 MB | Swift |
