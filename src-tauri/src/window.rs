//! The windows themselves.

use objc2_app_kit::NSWindow;
use objc2_foundation::NSString;
use tauri::utils::config::Color;
use tauri::{
    AppHandle, Emitter, Manager, TitleBarStyle, WebviewUrl, WebviewWindow, WebviewWindowBuilder,
    WindowEvent,
};
use tomito_core::{encode, text, Page, Settings, Text, Theme, Toggle};
use tomito_macos::store;

use crate::menu;
use crate::model::Model;

const TIMER: &str = "timer";
pub const PREFERENCES: &str = "preferences";

/// Opens the window of a page, or brings it to the front.
pub fn show(app: &AppHandle, page: Page) {
    if let Err(error) = try_show(app, page) {
        eprintln!("window: {error}");
    }
}

fn try_show(app: &AppHandle, page: Page) -> tauri::Result<()> {
    let label = if page == Page::Timer { TIMER } else { PREFERENCES };
    if let Some(window) = app.get_webview_window(label) {
        if page == Page::About {
            window.emit_to(label, "page", page)?;
        }
        window.unminimize()?;
        window.show()?;
        return window.set_focus();
    }
    let settings = app.state::<Model>().settings();
    let address = format!("index.html#{}", encode(&page).trim_matches('"'));
    let builder = WebviewWindowBuilder::new(app, label, WebviewUrl::App(address.into()))
        .title(title(label, &settings))
        .center()
        .title_bar_style(TitleBarStyle::Overlay)
        .hidden_title(true)
        .always_on_top(settings.is_on(Toggle::KeepWindowFront))
        .theme(window_theme(settings.theme))
        .background_color(background(settings.theme))
        .visible(false);
    let window = if label == TIMER {
        builder.inner_size(440.0, 580.0).min_inner_size(360.0, 500.0).build()?
    } else {
        builder.inner_size(720.0, 540.0).resizable(false).maximizable(false).build()?
    };
    let handle = app.clone();
    window.on_window_event(move |event| {
        if matches!(event, WindowEvent::Focused(_)) {
            menu::focus_changed(&handle);
        }
    });
    remember_frame(&window, label)?;
    window.show()?;
    menu::prepare(app);
    window.set_focus()
}

/// Puts the window where it was the last time, and lets macOS save every later change.
fn remember_frame(window: &WebviewWindow, label: &str) -> tauri::Result<()> {
    let name = NSString::from_str(label);
    // SAFETY: Tauri returns the NSWindow of this window, which is alive, on the main thread.
    let window = unsafe { &*window.ns_window()?.cast::<NSWindow>() };
    // False the first time, when nothing is saved: the window stays in the center.
    window.setFrameUsingName(&name);
    window.setFrameAutosaveName(&name);
    Ok(())
}

fn title(label: &str, settings: &Settings) -> &'static str {
    let name = if label == TIMER { Text::AppName } else { Text::Preferences };
    text(settings.language, name)
}

fn window_theme(theme: Theme) -> Option<tauri::Theme> {
    match theme {
        Theme::Dark => Some(tauri::Theme::Dark),
        Theme::Light => Some(tauri::Theme::Light),
        Theme::System => None,
    }
}

/// Shown until the page paints: the background of the theme in `src/app.css`.
fn background(theme: Theme) -> Color {
    let dark = match theme {
        Theme::Dark => true,
        Theme::Light => false,
        Theme::System => store::system_is_dark(),
    };
    if dark {
        Color(0x0b, 0x0e, 0x14, 0xff)
    } else {
        Color(0xfc, 0xfc, 0xfc, 0xff)
    }
}

/// Closes the timer. Preferences stay open.
pub fn close_timer(app: &AppHandle) {
    close(app.get_webview_window(TIMER));
}

/// Closes the window in front.
pub fn close_focused(app: &AppHandle) {
    let mut windows = app.webview_windows().into_values();
    close(windows.find(|window| window.is_focused().unwrap_or(false)));
}

fn close(window: Option<WebviewWindow>) {
    if let Some(Err(error)) = window.map(|window| window.close()) {
        eprintln!("window: {error}");
    }
}

/// Applies the preferences to the open windows.
pub fn update(app: &AppHandle) {
    let settings = app.state::<Model>().settings();
    for (label, window) in app.webview_windows() {
        let result = window
            .set_title(title(&label, &settings))
            .and_then(|()| window.set_theme(window_theme(settings.theme)))
            .and_then(|()| window.set_always_on_top(settings.is_on(Toggle::KeepWindowFront)));
        if let Err(error) = result {
            eprintln!("window: {error}");
        }
    }
}
