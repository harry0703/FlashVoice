//! Cross-platform permission checks used by the desktop onboarding flow.
//!
//! macOS requires explicit microphone, system-audio capture, and accessibility checks. Other supported platforms
//! expose the same command contract while delegating to their native capability checks or platform defaults.

mod commands;

const PLUGIN_NAME: &str = "permissions";

fn make_specta_builder<R: tauri::Runtime>() -> tauri_specta::Builder<R> {
    tauri_specta::Builder::<R>::new()
        .plugin_name(PLUGIN_NAME)
        .commands(tauri_specta::collect_commands![
            commands::check_microphone_permission,
            commands::check_system_audio_permission,
            commands::check_accessibility_permission,
            commands::request_microphone_permission,
            commands::request_system_audio_permission,
            commands::request_accessibility_permission,
            commands::open_microphone_settings,
            commands::open_system_audio_settings,
            commands::open_accessibility_settings,
            commands::get_all_permissions_status,
            commands::is_macos,
        ])
        .error_handling(tauri_specta::ErrorHandlingMode::Throw)
}

/// Build the Tauri permissions plugin and export its command types for the frontend bindings.
pub fn init<R: tauri::Runtime>() -> tauri::plugin::TauriPlugin<R> {
    let specta_builder = make_specta_builder();

    tauri::plugin::Builder::new(PLUGIN_NAME)
        .invoke_handler(specta_builder.invoke_handler())
        .build()
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn export_types() {
        make_specta_builder::<tauri::Wry>()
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
