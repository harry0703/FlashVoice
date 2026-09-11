use lazy_static::lazy_static;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use tauri::plugin::{Builder, TauriPlugin};

#[cfg(target_os = "windows")]
mod windows;

#[cfg(target_os = "macos")]
mod macos;

#[cfg(target_os = "linux")]
mod linux;

#[derive(Clone, serde::Serialize, specta::Type, tauri_specta::Event)]
#[serde(rename_all = "camelCase")]
/// Platform-neutral keyboard event emitted by the native key hook.
pub struct KeyEventPayload {
    /// Normalized key name, such as `LeftCtrl` or `RightShift`.
    pub keycode: String,
    /// Platform-specific raw key code used to recognize keys such as macOS Fn.
    pub raw_code: u32,
    /// Physical transition, either `down` or `up`.
    pub event_type: String,
}

lazy_static! {
    pub(crate) static ref APP_HANDLE: Mutex<Option<tauri::AppHandle>> = Mutex::new(None);
}

pub(crate) static IS_LISTENING: AtomicBool = AtomicBool::new(false);

pub(crate) static SHOULD_STOP: AtomicBool = AtomicBool::new(false);

#[tauri::command]
#[specta::specta]
/// Starts the native keyboard listener if it is not already running.
fn start_listen(app: tauri::AppHandle) {
    if IS_LISTENING.load(Ordering::SeqCst) {
        return;
    }

    SHOULD_STOP.store(false, Ordering::SeqCst);

    if let Ok(mut guard) = APP_HANDLE.lock() {
        *guard = Some(app);
    }

    IS_LISTENING.store(true, Ordering::SeqCst);

    #[cfg(target_os = "windows")]
    windows::start_hook_thread();

    #[cfg(target_os = "macos")]
    macos::start_hook_thread();

    #[cfg(target_os = "linux")]
    linux::start_hook_thread();
}

#[tauri::command]
#[specta::specta]
/// Stops the native keyboard listener and releases its application handle.
fn stop_listen() {
    if !IS_LISTENING.load(Ordering::SeqCst) {
        return;
    }

    SHOULD_STOP.store(true, Ordering::SeqCst);

    #[cfg(target_os = "windows")]
    windows::stop_hook_thread();

    #[cfg(target_os = "macos")]
    macos::stop_hook_thread();

    #[cfg(target_os = "linux")]
    linux::stop_hook_thread();

    if let Ok(mut guard) = APP_HANDLE.lock() {
        *guard = None;
    }
}

#[tauri::command]
#[specta::specta]
/// Returns whether the native keyboard listener is running.
fn is_listening() -> bool {
    IS_LISTENING.load(Ordering::SeqCst)
}

const PLUGIN_NAME: &str = "keyhook";

fn make_specta_builder() -> tauri_specta::Builder<tauri::Wry> {
    tauri_specta::Builder::<tauri::Wry>::new()
        .plugin_name(PLUGIN_NAME)
        .commands(tauri_specta::collect_commands![
            start_listen,
            stop_listen,
            is_listening
        ])
        .events(tauri_specta::collect_events![KeyEventPayload])
}

pub fn init() -> TauriPlugin<tauri::Wry> {
    let specta_builder = make_specta_builder();
    Builder::new(PLUGIN_NAME)
        .invoke_handler(specta_builder.invoke_handler())
        .setup(move |app, _api| {
            let specta_builder = make_specta_builder();
            specta_builder.mount_events(app);
            Ok(())
        })
        .build()
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn export_types() {
        make_specta_builder()
            .export(
                specta_typescript::Typescript::default()
                    .header("// @ts-nocheck\n\n")
                    .formatter(flashvoice_utils::format_generated_typescript)
                    .bigint(specta_typescript::BigIntExportBehavior::Number),
                "./js/bindings.gen.ts",
            )
            .unwrap()
    }
}
