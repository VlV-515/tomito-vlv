//! Every text of the app, in English and Spanish.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::timer::Phase;

/// Interface language.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Language {
    /// English, the default.
    English,
    /// Spanish.
    Spanish,
}

impl Language {
    /// Every language.
    pub const ALL: [Self; 2] = [Self::English, Self::Spanish];

    /// Stored name.
    pub fn raw_value(self) -> &'static str {
        match self {
            Self::English => "english",
            Self::Spanish => "spanish",
        }
    }

    /// Parses a stored name.
    pub fn from_raw(raw: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|l| l.raw_value() == raw)
    }
}

macro_rules! texts {
    ($($id:ident $key:literal: $english:literal, $spanish:literal;)*) => {
        /// Name of a text.
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        #[allow(missing_docs)]
        pub enum Text { $($id,)* }

        impl Text {
            /// Every text.
            pub const ALL: &'static [Self] = &[$(Self::$id,)*];

            /// Name in `texts.json`.
            pub fn key(self) -> &'static str {
                match self { $(Self::$id => $key,)* }
            }
        }

        /// A text in a language.
        pub fn text(language: Language, text: Text) -> &'static str {
            match (text, language) {
                $((Text::$id, Language::English) => $english,
                  (Text::$id, Language::Spanish) => $spanish,)*
            }
        }
    };
}

texts! {
    AppName "appName": "Tomito vlv", "Tomito vlv";
    Start "start": "Start", "Iniciar";
    Pause "pause": "Pause", "Pausar";
    Resume "resume": "Resume", "Reanudar";
    Stop "stop": "Stop", "Detener";
    Skip "skip": "Skip", "Saltar";
    Restart "restart": "Restart", "Reiniciar";
    StartPauseResume "startPauseResume": "Start/Pause/Resume", "Iniciar/Pausar/Reanudar";
    Preferences "settings": "Preferences", "Preferencias";
    Quit "quit": "Quit Tomito vlv", "Cerrar Tomito vlv";
    AboutTitle "aboutTitle": "About Tomito vlv", "Acerca de Tomito vlv";
    SessionCount "sessionCount": "Completed sessions", "Sesiones completadas";
    General "general": "General", "General";
    Appearance "appearance": "Appearance", "Apariencia";
    Advanced "advanced": "Advanced", "Avanzado";
    SessionDuration "sessionDuration": "Session duration", "Duración de sesión";
    ShortBreak "shortBreak": "Short break", "Pausa corta";
    LongBreak "longBreak": "Long break", "Pausa larga";
    LongBreakEvery "longBreakEvery": "Long break every", "Pausa larga cada";
    Sessions "sessions": "sessions", "sesiones";
    Minutes "minutes": "minutes", "minutos";
    AutoSession "autoSession": "Start sessions automatically", "Iniciar sesión automáticamente";
    AutoBreak "autoBreak": "Start breaks automatically", "Iniciar pausas automáticamente";
    Breaks "breaks": "Enable breaks", "Activar pausas";
    LanguageTitle "languageTitle": "Language", "Idioma";
    ThemeTitle "theme": "Theme", "Tema";
    AccentTitle "accent": "Accent", "Acento";
    Window "window": "Window", "Ventana";
    HideWhenRunning "hideWhenRunning": "Hide when timer starts", "Ocultar al iniciar temporizador";
    ShowWhenFinished "showWhenFinished": "Show when phase ends", "Mostrar al terminar fase";
    KeepFront "keepFront": "Keep window in front", "Mantener ventana al frente";
    Sleep "sleep": "Mac sleep", "Reposo de la Mac";
    KeepAwake "keepAwake": "Keep Mac awake while timer is active", "Evitar que la Mac entre en reposo mientras el temporizador está activo";
    PauseOnSleep "pauseOnSleep": "Pause when Mac sleeps", "Pausar cuando la Mac entra en reposo";
    ResumeOnWake "resumeOnWake": "Resume when Mac wakes", "Reanudar cuando la Mac despierta";
    SourceCode "sourceCode": "Open source", "Código abierto";
    Version "version": "Version", "Versión";
    GitHub "github": "GitHub", "GitHub";
    SourceForge "sourceForge": "SourceForge", "SourceForge";
    Tomato "tomato": "Tomato", "Tomate";
    Forest "forest": "Forest", "Bosque";
    CurrentPhase "phaseName": "Current phase", "Fase actual";
    System "system": "System", "Automático";
    Light "light": "Light", "Claro";
    Dark "dark": "Dark", "Oscuro";
    // New in version 2, or fixed in English inside the views of version 1.
    Session "session": "Session", "Sesión";
    Durations "durations": "Durations", "Duraciones";
    Cycle "cycle": "Cycle", "Ciclo";
    About "about": "About", "Acerca de";
    Timer "timer": "Timer", "Temporizador";
    Edit "edit": "Edit", "Edición";
    ShowTimer "showTimer": "Show Timer", "Mostrar temporizador";
    CloseWindow "closeWindow": "Close Window", "Cerrar ventana";
    Ready "ready": "Ready to start", "Listo para iniciar";
    Paused "paused": "Paused", "En pausa";
    Running "running": "In progress", "En curso";
    KeepAwakeHint "keepAwakeHint": "The display also stays on. Nothing changes while the timer is paused.", "La pantalla también queda encendida. En pausa no cambia nada.";
    Tagline "tagline": "A calmer Pomodoro timer for macOS.", "Un temporizador Pomodoro más tranquilo para macOS.";
    Promise "promise": "Made for focused work. Private by design.", "Hecho para concentrarse. Privado por diseño.";
}

/// Name of a phase.
pub fn phase_title(language: Language, phase: Phase) -> &'static str {
    text(
        language,
        match phase {
            Phase::Session => Text::Session,
            Phase::ShortBreak => Text::ShortBreak,
            Phase::LongBreak => Text::LongBreak,
        },
    )
}

/// Title of the notification for a phase that ended.
pub fn phase_complete(language: Language, phase: Phase) -> String {
    let suffix = match language {
        Language::English => "complete",
        Language::Spanish => "terminada",
    };
    format!("{} {suffix}", phase_title(language, phase))
}

/// Body of the notification for a phase that ended, depending on the one that follows.
pub fn phase_next(language: Language, next: Phase) -> &'static str {
    match (next, language) {
        (Phase::Session, Language::English) => "Ready for a new session.",
        (Phase::Session, Language::Spanish) => "Listo para una nueva sesión.",
        (_, Language::English) => "Time for a break.",
        (_, Language::Spanish) => "Es momento de tomar una pausa.",
    }
}

/// The texts as the interface reads them, in `src/lib/texts.json`.
pub fn texts_json() -> String {
    let all: BTreeMap<_, BTreeMap<_, _>> = Language::ALL
        .into_iter()
        .map(|l| (l.raw_value(), Text::ALL.iter().map(|t| (t.key(), text(l, *t))).collect()))
        .collect();
    serde_json::to_string_pretty(&all).unwrap_or_default() + "\n"
}
