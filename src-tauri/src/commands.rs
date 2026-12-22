//! What the interface can ask for. Every change goes through here and comes back as `state`.

use std::collections::BTreeMap;

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager};
use tomito_core::{
    Accent, Action, Language, Page, Quantity, Settings, Snapshot, Theme, ToAgent, Toggle,
};

use crate::links::Link;
use crate::model::Model;
use crate::{menu, window};

/// Everything the interface shows. Mirrored in `src/lib/types.ts`.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct State {
    language: Language,
    theme: Theme,
    accent: Accent,
    toggles: BTreeMap<&'static str, bool>,
    quantities: BTreeMap<&'static str, u32>,
    timer: Snapshot,
    version: String,
}

fn snapshot(app: &AppHandle) -> State {
    let model = app.state::<Model>();
    let settings = model.settings();
    State {
        language: settings.language,
        theme: settings.theme,
        accent: settings.accent,
        toggles: Toggle::ALL.map(|t| (t.key(), settings.is_on(t))).into(),
        quantities: Quantity::ALL.map(|q| (q.key(), settings.quantity(q))).into(),
        timer: model.timer(),
        version: app.package_info().version.to_string(),
    }
}

/// Sends the state to every window.
pub fn emit_state(app: &AppHandle) {
    if let Err(error) = app.emit("state", snapshot(app)) {
        eprintln!("state: {error}");
    }
}

fn update(app: &AppHandle, change: impl FnOnce(&mut Settings)) {
    app.state::<Model>().update(change);
    crate::send(ToAgent::SettingsChanged);
    window::update(app);
    menu::update(app);
    emit_state(app);
}

fn known<T>(value: Option<T>, name: &str) -> Result<T, String> {
    value.ok_or_else(|| format!("unknown value: {name}"))
}

#[tauri::command]
pub fn state(app: AppHandle) -> State {
    snapshot(&app)
}

#[tauri::command]
pub fn act(action: Action) {
    crate::send(ToAgent::Act(action));
}

#[tauri::command]
pub fn set_toggle(app: AppHandle, key: &str, on: bool) -> Result<(), String> {
    let toggle = known(Toggle::from_key(key), key)?;
    update(&app, |s| s.set_toggle(toggle, on));
    Ok(())
}

#[tauri::command]
pub fn set_quantity(app: AppHandle, key: &str, value: i64) -> Result<(), String> {
    let quantity = known(Quantity::from_key(key), key)?;
    update(&app, |s| s.set_quantity(quantity, value));
    Ok(())
}

#[tauri::command]
pub fn set_language(app: AppHandle, language: Language) {
    update(&app, |s| s.language = language);
}

#[tauri::command]
pub fn set_theme(app: AppHandle, theme: Theme) {
    update(&app, |s| s.theme = theme);
}

#[tauri::command]
pub fn set_accent(app: AppHandle, accent: Accent) {
    update(&app, |s| s.accent = accent);
}

/// Asynchronous because creating a window inside a synchronous command can block.
#[tauri::command]
pub async fn show(app: AppHandle, page: Page) -> Result<(), String> {
    let handle = app.clone();
    app.run_on_main_thread(move || window::show(&handle, page)).map_err(|error| error.to_string())
}

#[tauri::command]
pub fn open_link(link: Link) {
    link.open();
}
