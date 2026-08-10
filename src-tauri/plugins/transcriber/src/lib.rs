use tauri::{
    plugin::{Builder, TauriPlugin},
    Manager,
};
use tauri_specta::collect_commands;

pub use models::*;

mod commands;
mod error;
mod models;
mod service;
mod stt_client;
mod stt_client_sensevoice_sherpa;

pub use error::{Error, Result};
pub use stt_client::SttClient;

const PLUGIN_NAME: &str = "transcriber";

fn make_specta_builder() -> tauri_specta::Builder<tauri::Wry> {
    tauri_specta::Builder::<tauri::Wry>::new()
        .plugin_name(PLUGIN_NAME)
        .commands(collect_commands![
            commands::transcribe,
            commands::cancel_transcription,
            commands::unload_model
        ])
        .events(tauri_specta::collect_events![TranscriptionEvent])
}

pub fn init() -> TauriPlugin<tauri::Wry> {
    let specta_builder = make_specta_builder();
    Builder::new(PLUGIN_NAME)
        .invoke_handler(specta_builder.invoke_handler())
        .setup(move |app, _api| {
            let models_dir = app
                .path()
                .app_data_dir()
                .map_err(Box::<dyn std::error::Error>::from)?
                .join("models")
                .to_path_buf();
            specta_builder.mount_events(app);
            app.manage(service::TranscriberService::new(
                app.app_handle().clone(),
                models_dir,
            ));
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
