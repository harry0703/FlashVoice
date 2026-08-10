use tauri::Manager;

use crate::ListenerPluginExt;

fn default_true() -> bool {
    true
}

#[derive(Clone, Debug, serde::Deserialize, specta::Type)]
pub struct SessionConfig {
    #[serde(default = "default_true")]
    pub record_mic: bool,
    #[serde(default = "default_true")]
    pub record_system: bool,
    #[serde(default)]
    pub language: Option<String>,
    #[serde(default)]
    pub keywords: Vec<String>,
    #[serde(default)]
    pub model_filename: Option<String>,
    #[serde(default)]
    pub save_audio: bool,
}

impl SessionConfig {
    pub fn to_stt_config<R: tauri::Runtime>(
        &self,
        app: &tauri::AppHandle<R>,
    ) -> Result<crate::stt_client_manager::SttEngineConfig, crate::Error> {
        let filename = self
            .model_filename
            .as_deref()
            .filter(|filename| !filename.trim().is_empty())
            .ok_or_else(|| {
                crate::Error::ModelFileNotExist("model filename not defined".to_string())
            })?;

        let models_dir = app
            .path()
            .app_data_dir()
            .map_err(|error| {
                crate::Error::ModelFileNotExist(format!(
                    "failed to resolve models directory: {error}"
                ))
            })?
            .join("models");
        let model_path = flashvoice_utils::resolve_existing_model_path(&models_dir, filename)
            .map_err(|error| crate::Error::ModelFileNotExist(error.to_string()))?
            .to_string_lossy()
            .to_string();

        let available_threads = std::thread::available_parallelism()
            .map(|count| count.get())
            .unwrap_or(1);
        let threads = (available_threads as f32 / 2.0).ceil() as i32;

        if threads < 1 {
            return Err(crate::Error::ModelFileNotExist(
                "invalid inference thread count".to_string(),
            ));
        }

        let cfg = crate::stt_client_manager::SttEngineConfig {
            model_path: model_path.clone(),
            language: self.language.clone().unwrap_or_else(|| "auto".to_string()),
            threads,
        };
        Ok(cfg)
    }
}

#[tauri::command]
#[specta::specta]
pub async fn load_model<R: tauri::Runtime>(
    app: tauri::AppHandle<R>,
    config: SessionConfig,
) -> Result<(), String> {
    let stt_config = config.to_stt_config(&app).map_err(|e| e.to_string())?;
    tracing::info!("[listener] load speech recognition model");
    crate::stt_client_manager::SttClientManager::get_or_create_client(&app, stt_config)
        .await
        .map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
#[specta::specta]
pub async fn list_microphone_devices<R: tauri::Runtime>(
    app: tauri::AppHandle<R>,
) -> Result<Vec<String>, String> {
    app.list_microphone_devices()
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
#[specta::specta]
pub async fn start_session<R: tauri::Runtime>(
    app: tauri::AppHandle<R>,
    session_id: String,
    config: SessionConfig,
) -> Result<(), String> {
    if !crate::fsm::is_safe_session_id(&session_id) {
        return Err("Invalid recording session id".to_string());
    }
    app.start_session(session_id, config).await;
    match app.get_state().await {
        crate::fsm::State::RunningActive { .. } => Ok(()),
        _ => Err(crate::Error::StartSessionFailed.to_string()),
    }
}

#[tauri::command]
#[specta::specta]
pub async fn stop_session<R: tauri::Runtime>(app: tauri::AppHandle<R>) -> Result<(), String> {
    tracing::info!("[listener] stop_session command started");

    let initial_state = app.get_state().await;
    tracing::info!("[listener] stop_session current state: {:?}", initial_state);

    if matches!(initial_state, crate::fsm::State::Inactive { .. }) {
        tracing::info!("[listener] stop_session already inactive, no need to stop");
        return Ok(());
    }

    app.stop_session().await;

    tracing::info!(
        "[listener] stop_session trigger stop, start polling to wait for state to become Inactive"
    );

    let max_attempts = 300;
    let mut attempts = 0;

    loop {
        tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;

        let current_state = app.get_state().await;

        match current_state {
            crate::fsm::State::Inactive { .. } => {
                tracing::info!(
                    "[listener] stop_session success, attempts: {}, time: {} ms",
                    attempts,
                    attempts * 100
                );
                return Ok(());
            }
            crate::fsm::State::Stopping { .. } => {
                attempts += 1;
                if attempts >= max_attempts {
                    tracing::error!("[listener] stop_session wait timeout (30 seconds), current state: Stopping");
                    return Err(crate::Error::StopSessionFailed.to_string());
                }

                if attempts % 10 == 0 {
                    tracing::debug!(
                        "[listener] stop_session waiting... waiting for {} seconds",
                        attempts / 10
                    );
                }
            }
            _ => {
                tracing::error!(
                    "[listener] stop_session unexpected state: {:?}",
                    current_state
                );
                return Err(crate::Error::StopSessionFailed.to_string());
            }
        }
    }
}

#[tauri::command]
#[specta::specta]
pub async fn pause_session<R: tauri::Runtime>(app: tauri::AppHandle<R>) -> Result<(), String> {
    app.pause_session().await;
    match app.get_state().await {
        crate::fsm::State::RunningPaused { .. } => Ok(()),
        _ => Err(crate::Error::PauseSessionFailed.to_string()),
    }
}

#[tauri::command]
#[specta::specta]
pub async fn resume_session<R: tauri::Runtime>(app: tauri::AppHandle<R>) -> Result<(), String> {
    app.resume_session().await;
    match app.get_state().await {
        crate::fsm::State::RunningActive { .. } => Ok(()),
        _ => Err(crate::Error::ResumeSessionFailed.to_string()),
    }
}

#[tauri::command]
#[specta::specta]
pub async fn get_state<R: tauri::Runtime>(
    app: tauri::AppHandle<R>,
) -> Result<crate::fsm::State, String> {
    Ok(app.get_state().await)
}
