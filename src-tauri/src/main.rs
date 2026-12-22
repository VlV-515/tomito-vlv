//! Windows of Tomito vlv: the timer and Preferences, in a process that ends when both are closed.
//!
//! The background process starts it and keeps the time, see `crates/agent/src/windows.rs`. With
//! the name of a page as argument, as in development, it works alone and the timer does not run.
//!
//! All state changes happen on the main thread: Tauri runs synchronous commands and window events
//! there.
#![warn(clippy::undocumented_unsafe_blocks)]

mod commands;
mod links;
mod menu;
mod model;
mod window;

use std::io::{self, Write};
use std::thread;

use tauri::{AppHandle, Manager, RunEvent};
use tomito_core::{decode, encode, Page, ToAgent, ToWindows};

use model::Model;

fn main() {
    let alone = std::env::args().nth(1).and_then(|name| decode::<Page>(&format!("\"{name}\"")));
    let app = tauri::Builder::default()
        // The menu takes longer than the window, so it comes right after it.
        .enable_macos_default_menu(false)
        .on_menu_event(menu::choose)
        .invoke_handler(tauri::generate_handler![
            commands::state,
            commands::act,
            commands::set_toggle,
            commands::set_quantity,
            commands::set_language,
            commands::set_theme,
            commands::set_accent,
            commands::show,
            commands::open_link,
        ])
        .setup(move |app| {
            app.manage(Model::load());
            app.manage(menu::TimerKeys::default());
            match alone {
                Some(page) => window::show(app.handle(), page),
                None => follow_background_process(app.handle().clone()),
            }
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("the bundled configuration is valid");

    app.run(|app, event| match event {
        // macOS may send "open again" to either process.
        RunEvent::Reopen { .. } => window::show(app, Page::Timer),
        // Closing the last window also ends this process, but then none is left. With windows
        // still open, the user chose Quit in the Dock.
        RunEvent::Exit if !app.webview_windows().is_empty() => send(ToAgent::Quit),
        _ => {}
    });
}

/// Does what the background process says, and quits when it does.
fn follow_background_process(app: AppHandle) {
    thread::spawn(move || {
        for line in io::stdin().lines().map_while(Result::ok) {
            let Some(message) = decode::<ToWindows>(&line) else { continue };
            let handle = app.clone();
            if app.run_on_main_thread(move || receive(&handle, message)).is_err() {
                break;
            }
        }
        app.exit(0);
    });
}

fn receive(app: &AppHandle, message: ToWindows) {
    match message {
        ToWindows::Show(page) => window::show(app, page),
        ToWindows::HideTimer => window::close_timer(app),
        ToWindows::Timer(snapshot) => {
            app.state::<Model>().set_timer(snapshot);
            commands::emit_state(app);
        }
    }
}

/// Failing means that the background process ended, and this one follows it.
fn send(message: ToAgent) {
    let _ = writeln!(io::stdout(), "{}", encode(&message));
}
