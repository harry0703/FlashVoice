use tauri::Manager;
use tauri_plugin_windows::{FlashVoiceWindow, WindowsPluginExt};

#[tokio::main]
pub async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tauri::async_runtime::set(tokio::runtime::Handle::current());

    tracing::info!("FlashVoice starting...");

    let mut builder = tauri::Builder::default();

    builder = builder.plugin(tauri_plugin_single_instance::init(|app, _argv, _cwd| {
        if let Err(error) = app.window_show(FlashVoiceWindow::Main, None) {
            tracing::error!(%error, "Failed to show the main window from the single-instance handler");
        }
    }));

    #[cfg(target_os = "macos")]
    {
        builder = builder.plugin(tauri_nspanel::init());
    }

    builder = builder
        .plugin(tauri_plugin_listener::init())
        .plugin(tauri_plugin_misc::init())
        .plugin(tauri_plugin_keyhook::init())
        .plugin(tauri_plugin_permissions::init())
        .plugin(tauri_plugin_textinject::init())
        .plugin(tauri_plugin_transcriber::init())
        .plugin(tauri_plugin_trayv2::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_store::Builder::default().build())
        .plugin(tauri_plugin_os::init())
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_persisted_scope::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_window_state::Builder::default().build())
        .plugin(tauri_plugin_deep_link::init())
        .plugin(tauri_plugin_clipboard_manager::init())
        .plugin(tauri_plugin_http::init())
        .plugin(tauri_plugin_windows::init())
        .plugin(tauri_plugin_process::init())
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            Some(vec![]),
        ));

    #[cfg(not(debug_assertions))]
    {
        let plugin = tauri_plugin_prevent_default::init();
        builder = builder.plugin(plugin);
    }

    let app = builder
        .on_window_event(tauri_plugin_windows::on_window_event)
        // .on_menu_event(|app, event| {
        //     use tauri_plugin_tray::handle_menu_event;
        //     handle_menu_event(app, event.id().clone());
        // })
        .setup(move |app| {
            let app = app.handle().clone();

            {
                let log_dir = app.path().app_data_dir()?.join("logs");
                std::fs::create_dir_all(&log_dir)?;
                flashvoice_tracing_config::init_once(&log_dir);
                tracing::info!("\n\n********** FlashVoice application started **********\n\n");
            }

            {
                use tauri_plugin_deep_link::DeepLinkExt;
                use tauri_plugin_windows::WindowsPluginExt;

                let app_clone = app.clone();

                app.deep_link().on_open_url(move |event| {
                    let urls = event.urls();
                    let Some(url) = urls.first() else {
                        tracing::warn!("Received a deep-link event without a URL");
                        return;
                    };

                    tracing::info!(
                        scheme = url.scheme(),
                        "Received a deep link; showing the main window"
                    );
                    if let Err(error) = app_clone.window_show(FlashVoiceWindow::Main, None) {
                        tracing::error!(%error, "Failed to show the main window for a deep link");
                    }
                });
            }

            {
                use tauri_plugin_trayv2::Trayv2PluginExt;
                app.create_tray_menu()?;
                app.create_app_menu()?;
            }

            Ok(())
        })
        .build(tauri::generate_context!())?;

    let app_handle = app.handle().clone();

    {
        use tauri_plugin_windows::WindowsPluginExt;

        if let Err(e) = app_handle.window_show(FlashVoiceWindow::Main, None) {
            tracing::error!("Failed to show the main window: {}", e);
        }
    }

    app.run(|_app, _event| {
        #[cfg(target_os = "macos")]
        if let tauri::RunEvent::Reopen { .. } = _event {
            if let Err(error) = FlashVoiceWindow::Main.show(_app, None) {
                tracing::error!(%error, "Failed to reopen the main window from the Dock");
            }
        }
    });

    Ok(())
}
