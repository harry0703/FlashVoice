use crate::{FlashVoiceWindow, KnownPosition, WindowsPluginExt};

#[tauri::command]
#[specta::specta]
pub async fn window_show(
    app: tauri::AppHandle<tauri::Wry>,
    window: FlashVoiceWindow,
    query: Option<String>,
) -> Result<(), String> {
    app.window_show(window, query).map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
#[specta::specta]
pub async fn window_hide(
    app: tauri::AppHandle<tauri::Wry>,
    window: FlashVoiceWindow,
) -> Result<(), String> {
    app.window_hide(window).map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
#[specta::specta]
pub async fn window_destroy(
    app: tauri::AppHandle<tauri::Wry>,
    window: FlashVoiceWindow,
) -> Result<(), String> {
    app.window_destroy(window).map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
#[specta::specta]
pub async fn window_position(
    app: tauri::AppHandle<tauri::Wry>,
    window: FlashVoiceWindow,
    pos: KnownPosition,
) -> Result<(), String> {
    app.window_position(window, pos)
        .map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
#[specta::specta]
pub async fn window_resize_default(
    app: tauri::AppHandle<tauri::Wry>,
    window: FlashVoiceWindow,
) -> Result<(), String> {
    app.window_resize_default(window)
        .map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
#[specta::specta]
pub async fn window_is_visible(
    app: tauri::AppHandle<tauri::Wry>,
    window: FlashVoiceWindow,
) -> Result<bool, String> {
    let v = app.window_is_visible(window).map_err(|e| e.to_string())?;
    Ok(v)
}

#[tauri::command]
#[specta::specta]
pub async fn window_get_floating(
    app: tauri::AppHandle<tauri::Wry>,
    window: FlashVoiceWindow,
) -> Result<bool, String> {
    let v = app.window_get_floating(window).map_err(|e| e.to_string())?;
    Ok(v)
}

#[tauri::command]
#[specta::specta]
pub async fn window_set_floating(
    app: tauri::AppHandle<tauri::Wry>,
    window: FlashVoiceWindow,
    v: bool,
) -> Result<(), String> {
    app.window_set_floating(window, v)
        .map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
#[specta::specta]
pub async fn window_minimize(
    app: tauri::AppHandle<tauri::Wry>,
    window: FlashVoiceWindow,
) -> Result<(), String> {
    if let Some(window) = window.get(&app) {
        window.minimize().map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[tauri::command]
#[specta::specta]
pub async fn window_maximize(
    app: tauri::AppHandle<tauri::Wry>,
    window: FlashVoiceWindow,
) -> Result<(), String> {
    if let Some(window) = window.get(&app) {
        window.maximize().map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[tauri::command]
#[specta::specta]
pub async fn window_unmaximize(
    app: tauri::AppHandle<tauri::Wry>,
    window: FlashVoiceWindow,
) -> Result<(), String> {
    if let Some(window) = window.get(&app) {
        window.unmaximize().map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[tauri::command]
#[specta::specta]
pub async fn window_close(
    app: tauri::AppHandle<tauri::Wry>,
    window: FlashVoiceWindow,
) -> Result<(), String> {
    if let Some(window) = window.get(&app) {
        window.close().map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[tauri::command]
#[specta::specta]
pub async fn window_is_maximized(
    app: tauri::AppHandle<tauri::Wry>,
    window: FlashVoiceWindow,
) -> Result<bool, String> {
    if let Some(window) = window.get(&app) {
        window.is_maximized().map_err(|e| e.to_string())
    } else {
        Ok(false)
    }
}

#[tauri::command]
#[specta::specta]
pub async fn window_restore_state(
    app: tauri::AppHandle<tauri::Wry>,
    window: FlashVoiceWindow,
) -> Result<(), String> {
    app.window_restore_state(window)
        .map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
#[specta::specta]
pub async fn window_save_state(
    app: tauri::AppHandle<tauri::Wry>,
    window: FlashVoiceWindow,
) -> Result<(), String> {
    app.window_save_state(window).map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
#[specta::specta]
pub async fn window_set_dock_visibility(
    app: tauri::AppHandle<tauri::Wry>,
    window: FlashVoiceWindow,
    visible: bool,
) -> Result<(), String> {
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    let _ = (&app, &window, visible);

    #[cfg(target_os = "macos")]
    let _ = &window;

    #[cfg(target_os = "macos")]
    {
        use tauri::ActivationPolicy;
        app.set_activation_policy(if visible {
            ActivationPolicy::Regular
        } else {
            ActivationPolicy::Accessory
        })
        .map_err(|e| e.to_string())?;
    }

    #[cfg(target_os = "windows")]
    {
        if let Some(win) = window.get(&app) {
            win.set_skip_taskbar(!visible).map_err(|e| e.to_string())?;
        }
    }

    Ok(())
}
