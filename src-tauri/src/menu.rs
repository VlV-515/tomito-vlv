//! Menus at the top of the screen while a window is in front.

use std::sync::{Mutex, PoisonError};

use tauri::menu::{MenuBuilder, MenuEvent, MenuItem, SubmenuBuilder};
use tauri::{AppHandle, Manager, Wry};
use tomito_core::{decode, text, Action, Page, Text, ToAgent};

use crate::model::Model;
use crate::window;

/// Items that take keys away from the text fields of Preferences.
#[derive(Default)]
pub struct TimerKeys(Mutex<Vec<(MenuItem<Wry>, &'static str)>>);

/// Writes the menus in the current language.
pub fn update(app: &AppHandle) {
    if let Err(error) = try_update(app) {
        eprintln!("menu: {error}");
    }
}

fn try_update(app: &AppHandle) -> tauri::Result<()> {
    let language = app.state::<Model>().settings().language;
    let t = |name| text(language, name);
    let item = |id: &str, name, keys: Option<&str>| MenuItem::with_id(app, id, t(name), true, keys);
    let (skip_keys, restart_keys) = ("Cmd+Right", "Cmd+Backspace");
    let skip = item("skip", Text::Skip, Some(skip_keys))?;
    let restart = item("restart", Text::Restart, Some(restart_keys))?;

    let main = SubmenuBuilder::new(app, t(Text::AppName))
        .item(&item("about", Text::AboutTitle, None)?)
        .separator()
        .item(&item("preferences", Text::Preferences, Some("Cmd+,"))?)
        .separator()
        .hide()
        .hide_others()
        .show_all()
        .separator()
        .item(&item("quit", Text::Quit, Some("Cmd+Q"))?)
        .build()?;
    let edit = SubmenuBuilder::new(app, t(Text::Edit))
        .undo()
        .redo()
        .separator()
        .cut()
        .copy()
        .paste()
        .select_all()
        .build()?;
    let timer = SubmenuBuilder::new(app, t(Text::Timer))
        .item(&item("toggle", Text::StartPauseResume, Some("Cmd+Enter"))?)
        .item(&skip)
        .item(&restart)
        .build()?;
    let window = SubmenuBuilder::new(app, t(Text::Window))
        .item(&item("timer", Text::ShowTimer, None)?)
        .separator()
        .minimize()
        .fullscreen()
        .item(&item("close", Text::CloseWindow, Some("Cmd+W"))?)
        .build()?;
    app.set_menu(MenuBuilder::new(app).items(&[&main, &edit, &timer, &window]).build()?)?;

    let keys = app.state::<TimerKeys>();
    *keys.0.lock().unwrap_or_else(PoisonError::into_inner) =
        vec![(skip, skip_keys), (restart, restart_keys)];
    focus_changed(app);
    Ok(())
}

/// Writes the menus the first time a window opens, once that window is on screen.
pub fn prepare(app: &AppHandle) {
    if app.menu().is_some() {
        return;
    }
    let handle = app.clone();
    std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_millis(50));
        let app = handle.clone();
        // It fails only if the app is closing.
        let _ = handle.run_on_main_thread(move || update(&app));
    });
}

/// ⌘→ and ⌘⌫ also edit text, so they reach the timer only when its window is in front.
pub fn focus_changed(app: &AppHandle) {
    let keys = app.state::<TimerKeys>();
    let keys = keys.0.lock().unwrap_or_else(PoisonError::into_inner).clone();
    let typing = app
        .get_webview_window(window::PREFERENCES)
        .is_some_and(|preferences| preferences.is_focused().unwrap_or(false));
    for (item, accelerator) in keys {
        if let Err(error) = item.set_accelerator((!typing).then_some(accelerator)) {
            eprintln!("menu: {error}");
        }
    }
}

pub fn choose(app: &AppHandle, event: MenuEvent) {
    let id = event.id().as_ref();
    let name = format!("\"{id}\"");
    if let Some(action) = decode::<Action>(&name) {
        crate::send(ToAgent::Act(action));
    } else if let Some(page) = decode::<Page>(&name) {
        window::show(app, page);
    } else if id == "quit" {
        crate::send(ToAgent::Quit);
    } else if id == "close" {
        window::close_focused(app);
    }
}
