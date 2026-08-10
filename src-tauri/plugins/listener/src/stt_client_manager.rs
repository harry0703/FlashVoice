use crate::stt_client::SttClient;
use crate::stt_client_sensevoice_sherpa::SenseVoiceSherpaClient;
use std::sync::OnceLock;
use tokio::sync::Mutex;

#[derive(Debug, Clone, Hash, PartialEq, Eq)]
pub struct SttEngineConfig {
    pub model_path: String,
    pub language: String,
    pub threads: i32,
}

#[derive(Clone)]
struct CachedSttClient {
    client: SttClient,
    config: SttEngineConfig,
}

pub struct SttClientManager {
    cached_client: Option<CachedSttClient>,
}

impl SttClientManager {
    /// Returns the process-wide model cache. Loading is serialized because the
    /// native model is expensive and duplicate loads can exhaust desktop memory.
    pub fn instance() -> &'static Mutex<SttClientManager> {
        static INSTANCE: OnceLock<Mutex<SttClientManager>> = OnceLock::new();

        INSTANCE.get_or_init(|| {
            tracing::info!("[listener] initialize global stt client manager");
            Mutex::new(SttClientManager {
                cached_client: None,
            })
        })
    }

    /// Reuses a recognizer only when all inference-affecting settings match.
    pub async fn get_or_create_client<R: tauri::Runtime>(
        app: &tauri::AppHandle<R>,
        config: SttEngineConfig,
    ) -> Result<SttClient, crate::Error> {
        let mut manager = Self::instance().lock().await;

        if let Some(ref cached) = manager.cached_client {
            if cached.config == config {
                tracing::info!("[listener] reuse cached SenseVoice client");
                return Ok(cached.client.clone());
            }
        }

        tracing::info!("[listener] create new SenseVoice client");

        let app = app.clone();
        let load_config = config.clone();
        let client = tokio::task::spawn_blocking(move || {
            Self::create_sensevoice_sherpa_client(&app, &load_config)
        })
        .await
        .map_err(|error| crate::Error::Other(format!("model loading task failed: {error}")))??;

        manager.cached_client = Some(CachedSttClient {
            client: client.clone(),
            config,
        });

        Ok(client)
    }

    fn create_sensevoice_sherpa_client<R: tauri::Runtime>(
        app: &tauri::AppHandle<R>,
        config: &SttEngineConfig,
    ) -> Result<SttClient, crate::Error> {
        let sherpa_client = SenseVoiceSherpaClient::builder()
            .model_path(&config.model_path)
            .language(&config.language)
            .threads(config.threads)
            .use_itn(true)
            .build(app)
            .map_err(|e| crate::Error::Other(e.to_string()))?;

        Ok(SttClient::new(sherpa_client))
    }

    pub async fn clear_cache() {
        let mut manager = Self::instance().lock().await;
        manager.cached_client = None;
        tracing::info!("[listener] clear stt client cache");
    }
}
