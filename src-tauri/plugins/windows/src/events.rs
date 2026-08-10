use tauri::Manager;
use tauri_specta::Event;

use crate::{FlashVoiceWindow, WindowsPluginExt};

fn emit_window_state_changed(
    app: &tauri::AppHandle,
    window: &tauri::Window,
    window_type: FlashVoiceWindow,
) {
    let is_maximized = window.is_maximized().unwrap_or(false);
    let is_fullscreen = window.is_fullscreen().unwrap_or(false);
    let is_minimized = window.is_minimized().unwrap_or(false);

    let event = WindowStateChanged {
        window: window_type,
        is_maximized,
        is_fullscreen,
        is_minimized,
    };

    if let Err(e) = event.emit(app) {
        tracing::warn!("Failed to emit the window-state change event: {:?}", e);
    }
}

pub fn on_window_event(window: &tauri::Window<tauri::Wry>, event: &tauri::WindowEvent) {
    let app = window.app_handle();

    match event {
        tauri::WindowEvent::CloseRequested { api, .. } => {
            match window.label().parse::<FlashVoiceWindow>() {
                Err(error) => {
                    tracing::warn!(%error, label = window.label(), "Failed to parse window label")
                }
                Ok(w) => {
                    if w == FlashVoiceWindow::Main {
                        tracing::info!("Main-window close requested; hiding instead of exiting");
                        if let Err(error) = app.window_save_state(w) {
                            tracing::error!(%error, "Failed to save window state");
                        }

                        if window.hide().is_ok() {
                            api.prevent_close();

                            if let Err(error) = app.handle_main_window_visibility(false) {
                                tracing::error!(%error, "Failed to update main-window visibility state");
                            }
                        }
                    }
                }
            }
        }

        tauri::WindowEvent::Resized(_) => {
            if let Ok(window_type) = window.label().parse::<FlashVoiceWindow>() {
                if window_type == FlashVoiceWindow::Main {
                    emit_window_state_changed(app, window, window_type);
                }
            }
        }

        tauri::WindowEvent::Destroyed => {
            let app = window.app_handle();
            let state = app.state::<crate::ManagedState>();

            match window.label().parse::<FlashVoiceWindow>() {
                Err(error) => {
                    tracing::warn!(%error, label = window.label(), "Failed to parse window label")
                }
                Ok(w) => {
                    match state.lock() {
                        Ok(mut guard) => {
                            guard.windows.remove(&w);
                        }
                        Err(_) => {
                            tracing::error!(
                                "Window state lock was poisoned; could not remove destroyed window"
                            );
                        }
                    }

                    if let Err(error) = app.handle_main_window_visibility(false) {
                        tracing::error!(%error, "Failed to update main-window visibility state");
                    }
                }
            }
        }
        _ => {}
    }
}

#[macro_export]
macro_rules! common_event_derives {
    ($item:item) => {
        #[derive(serde::Serialize, Clone, specta::Type, tauri_specta::Event)]
        $item
    };
}

common_event_derives! {
    pub struct WindowStateChanged {
        pub window: FlashVoiceWindow,
        pub is_maximized: bool,
        pub is_fullscreen: bool,
        pub is_minimized: bool,
    }
}
