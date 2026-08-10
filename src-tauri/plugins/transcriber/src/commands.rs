use crate::models::{TranscriptionOptions, TranscriptionResult};
use crate::service::TranscriberService;
use tauri::State;

#[tauri::command]
#[specta::specta]
pub async fn transcribe(
    state: State<'_, TranscriberService>,
    id: String,
    file_path: String,
    options: TranscriptionOptions,
) -> Result<TranscriptionResult, String> {
    state
        .transcribe(id, file_path, options)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
#[specta::specta]
pub async fn cancel_transcription(
    state: State<'_, TranscriberService>,
    id: String,
) -> Result<(), String> {
    state.cancel(&id).map_err(|error| error.to_string())
}

#[tauri::command]
#[specta::specta]
pub async fn unload_model(state: State<'_, TranscriberService>) -> Result<(), String> {
    state.unload_model();
    Ok(())
}
