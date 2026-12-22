// Appended to the original TimerState.swift by scripts/parity.sh, to reach its private `tick`.

/// Stands in for the real one, which needs an app bundle and would ask for permission.
struct UNUserNotificationCenter {
    static func current() -> Self { Self() }
    func requestAuthorization(options: UNAuthorizationOptions, _ done: (Bool, Error?) -> Void) {}
    func add(_ request: UNNotificationRequest) {}
}

extension TimerState {
    func replay(_ words: [String]) {
        switch words[0] {
        case "run": toggleRunning()
        case "start": start()
        case "stop": stop()
        case "restart": restart()
        case "skip": skip()
        case "apply": applySettings()
        case "tick": for _ in 0..<Int(words[1])! where isRunning { tick() }
        case "quantity": settings.setValue(words[1], Int(words[2])!)
        case "toggle": settings.setValue(words[1], words[2] == "true")
        default: fatalError(words[0])
        }
    }
    var report: String { "= \(phase.rawValue) \(formattedTime) \(isRunning) \(completedSessions)" }
}

extension TimerSettings {
    func setValue(_ key: String, _ value: Int) {
        switch key {
        case "sessionMinutes": sessionMinutes = value
        case "shortBreakMinutes": shortBreakMinutes = value
        case "longBreakMinutes": longBreakMinutes = value
        case "longBreakEvery": longBreakEvery = value
        default: fatalError(key)
        }
    }
    func setValue(_ key: String, _ value: Bool) {
        switch key {
        case "autoStartSession": autoStartSession = value
        case "autoStartBreak": autoStartBreak = value
        case "breaksEnabled": breaksEnabled = value
        default: fatalError(key)
        }
    }
}

@main
struct Harness {
    @MainActor static func main() {
        _ = NSApplication.shared
        switch CommandLine.arguments[1] {
        case "replay": replay()
        case "texts": texts()
        case "store": store()
        case "bugs": bugs()
        default: fatalError("unknown mode")
        }
    }

    /// Nothing here may take the focus or keep the display on.
    @MainActor static func quiet() -> TimerState {
        let state = TimerState()
        state.settings.showWhenFinished = false
        state.settings.keepMacAwake = false
        return state
    }

    @MainActor static func replay() {
        var state = quiet()
        var (steps, wrong) = (0, 0)
        while let line = readLine() {
            if line == "new" {
                state.pause()
                state = quiet()
            } else if line.hasPrefix("=") {
                steps += 1
                if line != state.report {
                    wrong += 1
                    if wrong <= 5 { print("step \(steps): Rust \(line), Swift \(state.report)") }
                }
            } else {
                state.replay(line.split(separator: " ").map(String.init))
            }
        }
        print("\(steps) steps, \(wrong) differences")
        exit(wrong == 0 && steps > 0 ? 0 : 1)
    }

    /// Every text that version 1 defines, by the name version 2 gives it.
    @MainActor static func texts() {
        var all: [String: [String: String]] = [:]
        for language in AppLanguage.allCases {
            let c = AppCopy(language: language)
            all[language.rawValue] = [
                "appName": c.appName, "start": c.start, "pause": c.pause, "resume": c.resume, "stop": c.stop,
                "skip": c.skip, "restart": c.restart, "startPauseResume": c.startPauseResume,
                "settings": c.settings, "quit": c.quit, "aboutTitle": c.aboutTitle, "sessionCount": c.sessionCount,
                "general": c.general, "appearance": c.appearance, "advanced": c.advanced,
                "sessionDuration": c.sessionDuration, "shortBreak": c.shortBreak, "longBreak": c.longBreak,
                "longBreakEvery": c.longBreakEvery, "sessions": c.sessions, "minutes": c.minutes,
                "autoSession": c.autoSession, "autoBreak": c.autoBreak, "breaks": c.breaks,
                "languageTitle": c.languageTitle, "theme": c.theme, "accent": c.accent, "window": c.window,
                "hideWhenRunning": c.hideWhenRunning, "showWhenFinished": c.showWhenFinished, "keepFront": c.keepFront,
                "sleep": c.sleep, "keepAwake": c.keepAwake, "pauseOnSleep": c.pauseOnSleep,
                "resumeOnWake": c.resumeOnWake, "sourceCode": c.sourceCode, "version": c.version,
                "github": c.github, "sourceForge": c.sourceForge, "tomato": c.tomato, "forest": c.forest,
                "phaseName": c.phaseName, "system": c.system, "light": c.light, "dark": c.dark,
                "session": c.phase(.session),
            ]
        }
        let data = try! JSONSerialization.data(withJSONObject: all, options: [.sortedKeys])
        print(String(decoding: data, as: UTF8.self))
    }

    /// Leaves in the preferences domain of this harness what version 1 would leave in its own.
    @MainActor static func store() {
        let s = TimerSettings()
        (s.sessionMinutes, s.shortBreakMinutes, s.longBreakMinutes, s.longBreakEvery) = (50, 10, 30, 3)
        (s.autoStartSession, s.autoStartBreak, s.breaksEnabled) = (true, true, false)
        (s.keepMacAwake, s.pauseOnSleep, s.resumeOnWake) = (false, false, true)
        (s.hideWhenRunning, s.showWhenFinished, s.keepWindowFront) = (true, false, true)
        (s.language, s.theme, s.accent) = (.spanish, .light, "forest")
        UserDefaults.standard.synchronize()
    }

    /// Shows the bugs that version 2 fixes.
    @MainActor static func bugs() {
        var state = quiet()
        state.settings.sessionMinutes = 25
        state.settings.longBreakEvery = 4
        state.settings.breaksEnabled = true
        state.applySettings()
        state.skip()
        print("skipping the first session gives: \(state.phase.rawValue)")
        state = quiet()
        state.start()
        for _ in 0..<300 { state.replay(["tick", "1"]) }
        state.pause()
        let before = state.formattedTime
        state.settings.shortBreakMinutes = 7
        state.applySettings()
        print("paused at \(before), after changing only the short break: \(state.formattedTime)")
    }
}
