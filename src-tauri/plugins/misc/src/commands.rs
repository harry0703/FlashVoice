use crate::client_metadata;
use futures_util::StreamExt;
use rodio::{Decoder, OutputStream, Sink};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use specta::Type;
use std::io::Cursor;
use std::path::Path;
use std::time::Duration;
use tauri::ipc::Channel;
use tauri::Manager;
use tokio::io::AsyncWriteExt;
use url::Url;

const DICTATION_START_WAV: &[u8] = include_bytes!("../assets/dictation-start.wav");

const DICTATION_STOP_WAV: &[u8] = include_bytes!("../assets/dictation-stop.wav");

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
/// Sound played at a dictation lifecycle boundary.
pub enum SoundEffectType {
    /// Dictation started.
    DictationStart,
    /// Dictation stopped.
    DictationStop,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct AppInfo {
    pub name: String,
    pub version: String,
    pub description: String,
    pub authors: String,
    pub crate_name: String,
    pub target_arch: String,
    pub platform: String,
    pub os_version: String,
    pub cpu_arch: String,
    /// Operating-system locale, such as `en-US`.
    pub os_locale: String,
    /// IANA time zone, such as `Asia/Shanghai`.
    pub os_timezone: String,
    /// Build environment: `dev` or `prod`.
    pub env: String,
}

#[tauri::command]
#[specta::specta]
pub async fn get_app_info<R: tauri::Runtime>(app: tauri::AppHandle<R>) -> Result<AppInfo, String> {
    let package_info = app.package_info();
    let sys_info = flashvoice_utils::get_system_info();
    let env = if cfg!(debug_assertions) {
        "dev"
    } else {
        "prod"
    };
    let app_info = AppInfo {
        name: package_info.name.clone(),
        version: package_info.version.to_string(),
        description: package_info.description.to_string(),
        authors: package_info.authors.to_string(),
        crate_name: package_info.crate_name.to_string(),
        target_arch: sys_info.target_arch,
        platform: sys_info.platform,
        os_version: sys_info.os_version,
        cpu_arch: sys_info.cpu_arch,
        os_locale: sys_info.locale,
        os_timezone: sys_info.timezone,
        env: env.to_string(),
    };

    Ok(app_info)
}

#[tauri::command]
#[specta::specta]
/// Returns metadata headers for the updater check. Header names and values are owned by Rust;
/// the frontend treats this list as an opaque input to the official Tauri updater API.
pub fn get_update_request_headers<R: tauri::Runtime>(
    app: tauri::AppHandle<R>,
    language: String,
) -> Vec<(String, String)> {
    client_metadata::update_request_headers(&app, language)
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
/// Progress emitted while a model is downloaded and verified.
pub struct DownloadProgress {
    /// Number of bytes written so far.
    pub downloaded: u64,
    /// Expected model size from the trusted model manifest.
    pub total: u64,
    /// Rounded completion percentage from 0 to 100.
    pub progress: i32,
}

fn normalize_expected_sha256(value: &str) -> Result<String, String> {
    let normalized = value.trim().to_ascii_lowercase();
    if normalized.len() != 64 || !normalized.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return Err("Expected SHA-256 must contain exactly 64 hexadecimal characters".to_string());
    }
    Ok(normalized)
}

async fn remove_partial_download(temp_path: &str) {
    if let Err(error) = tokio::fs::remove_file(temp_path).await {
        if error.kind() != std::io::ErrorKind::NotFound {
            tracing::warn!(error = %error, "Failed to remove partial model download");
        }
    }
}

async fn replace_model_file(temp_path: &str, destination: &str) -> Result<(), String> {
    let backup_path = format!("{destination}.backup");
    if let Err(error) = tokio::fs::remove_file(&backup_path).await {
        if error.kind() != std::io::ErrorKind::NotFound {
            return Err(format!("Failed to remove stale model backup: {error}"));
        }
    }

    // Windows cannot rename over an existing destination. Preserve the current
    // file until the verified replacement is installed so a failed rename does
    // not leave the application without a usable model.
    let had_existing_model = match tokio::fs::metadata(destination).await {
        Ok(metadata) if metadata.is_file() => {
            tokio::fs::rename(destination, &backup_path)
                .await
                .map_err(|error| format!("Failed to back up existing model: {error}"))?;
            true
        }
        Ok(_) => return Err("Existing model destination is not a file".to_string()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => false,
        Err(error) => return Err(format!("Failed to inspect existing model: {error}")),
    };

    if let Err(error) = tokio::fs::rename(temp_path, destination).await {
        if had_existing_model {
            if let Err(restore_error) = tokio::fs::rename(&backup_path, destination).await {
                return Err(format!(
                    "Failed to install model ({error}) and restore backup ({restore_error})"
                ));
            }
        }
        return Err(format!("Failed to install verified model: {error}"));
    }

    if had_existing_model {
        if let Err(error) = tokio::fs::remove_file(&backup_path).await {
            tracing::warn!(%error, "Failed to remove model backup after replacement");
        }
    }
    Ok(())
}

fn validate_model_download_url(value: &str, expected_filename: &str) -> Result<(), String> {
    let parsed = Url::parse(value).map_err(|_| "Model download URL is invalid".to_string())?;
    if parsed.scheme() != "https" || parsed.host_str() != Some("flashvoices.com") {
        return Err("Model downloads must use the official HTTPS endpoint".to_string());
    }

    let mut segments = parsed
        .path_segments()
        .ok_or_else(|| "Model download URL has no path".to_string())?;
    let filename = segments
        .next_back()
        .ok_or_else(|| "Model download URL has no filename".to_string())?;
    if !parsed.path().starts_with("/api/downloads/") || filename != expected_filename {
        return Err("Model download URL does not match the destination filename".to_string());
    }
    Ok(())
}

fn validate_model_destination(app_data_dir: &Path, destination: &Path) -> Result<(), String> {
    let models_dir = app_data_dir.join("models");
    if destination.parent() != Some(models_dir.as_path())
        || destination.extension().and_then(|value| value.to_str()) != Some("onnx")
    {
        return Err(
            "Model destination must be an ONNX file in the application models directory"
                .to_string(),
        );
    }
    Ok(())
}

fn validate_model_asset_url(value: &Url) -> Result<(), String> {
    const ALLOWED_HOSTS: &[&str] = &[
        "download.flashvoices.com",
        "huggingface.co",
        "www.modelscope.cn",
    ];
    if value.scheme() != "https"
        || !value
            .host_str()
            .is_some_and(|host| ALLOWED_HOSTS.contains(&host))
    {
        return Err("Model download redirect target is not allowed".to_string());
    }
    Ok(())
}

#[tauri::command]
#[specta::specta]
/// Streams a model to a temporary file, validates its size and SHA-256 digest,
/// and atomically moves it into the application model directory.
pub async fn download_file<R: tauri::Runtime>(
    app: tauri::AppHandle<R>,
    url: String,
    file_path: String,
    expected_size: u64,
    expected_sha256: String,
    language: String,
    on_progress: Channel<DownloadProgress>,
) -> Result<String, String> {
    if expected_size == 0 {
        return Err("Expected model size must be greater than zero".to_string());
    }

    let temp_path = format!("{file_path}.temp");
    let expected_sha256 = normalize_expected_sha256(&expected_sha256)?;
    let destination = Path::new(&file_path);
    let filename = destination
        .file_name()
        .and_then(|value| value.to_str())
        .ok_or_else(|| "Model destination filename is invalid".to_string())?;
    let app_data_dir = app
        .path()
        .app_data_dir()
        .map_err(|error| format!("Failed to resolve application data directory: {error}"))?;
    validate_model_destination(&app_data_dir, destination)?;
    validate_model_download_url(&url, filename)?;

    if let Some(parent) = std::path::Path::new(&file_path).parent() {
        tokio::fs::create_dir_all(parent)
            .await
            .map_err(|e| format!("Failed to create directory: {e}"))?;
    }

    let metadata_client = reqwest::Client::builder()
        .connect_timeout(Duration::from_secs(30))
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .map_err(|error| format!("Failed to build download client: {error}"))?;
    let initial_response = metadata_client
        .get(&url)
        .headers(client_metadata::request_headers(&app, language))
        .send()
        .await
        .map_err(|e| format!("Request failed: {e}"))?;

    // Client metadata belongs only to flashvoices.com. Follow the website redirect with a new request so installation
    // identifiers are never forwarded to the third-party model host.
    let response = if initial_response.status().is_redirection() {
        let location = initial_response
            .headers()
            .get(reqwest::header::LOCATION)
            .and_then(|value| value.to_str().ok())
            .ok_or_else(|| "Model download redirect has no valid location".to_string())?;
        let redirect_url = Url::parse(&url)
            .and_then(|base| base.join(location))
            .map_err(|_| "Model download redirect URL is invalid".to_string())?;
        validate_model_asset_url(&redirect_url)?;
        reqwest::Client::builder()
            .connect_timeout(Duration::from_secs(30))
            .redirect(reqwest::redirect::Policy::custom(|attempt| {
                if attempt.url().scheme() == "https" {
                    attempt.follow()
                } else {
                    attempt.stop()
                }
            }))
            .build()
            .map_err(|error| format!("Failed to build asset download client: {error}"))?
            .get(redirect_url)
            .send()
            .await
            .map_err(|error| format!("Model asset request failed: {error}"))?
    } else {
        initial_response
    };

    if !response.status().is_success() {
        return Err(format!("Download failed: HTTP {}", response.status()));
    }

    let response_size = response
        .headers()
        .get(reqwest::header::CONTENT_LENGTH)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.parse::<u64>().ok())
        .unwrap_or(0);
    if response_size > 0 && response_size != expected_size {
        return Err(format!(
            "Download response size mismatch: expected {expected_size} bytes, server declared {response_size} bytes"
        ));
    }

    let mut file = tokio::fs::File::create(&temp_path)
        .await
        .map_err(|e| format!("Failed to create temp file: {e}"))?;

    let mut stream = response.bytes_stream();
    let mut downloaded: u64 = 0;
    let mut last_progress: i32 = -1;
    let mut hasher = Sha256::new();

    let _ = on_progress.send(DownloadProgress {
        downloaded: 0,
        total: expected_size,
        progress: 0,
    });

    while let Some(chunk_result) = stream.next().await {
        let chunk = match chunk_result {
            Ok(chunk) => chunk,
            Err(error) => {
                drop(file);
                remove_partial_download(&temp_path).await;
                return Err(format!("Download stream error: {error}"));
            }
        };

        let next_downloaded = downloaded.saturating_add(chunk.len() as u64);
        if next_downloaded > expected_size {
            drop(file);
            remove_partial_download(&temp_path).await;
            return Err(format!(
                "Downloaded model exceeds expected size of {expected_size} bytes"
            ));
        }

        if let Err(error) = file.write_all(&chunk).await {
            drop(file);
            remove_partial_download(&temp_path).await;
            return Err(format!("Failed to write to file: {error}"));
        }

        downloaded = next_downloaded;
        hasher.update(&chunk);

        let progress = ((downloaded as f64 / expected_size as f64) * 100.0).round() as i32;

        if progress != last_progress {
            last_progress = progress;
            let _ = on_progress.send(DownloadProgress {
                downloaded,
                total: expected_size,
                progress,
            });
        }
    }

    if let Err(error) = file.flush().await {
        drop(file);
        remove_partial_download(&temp_path).await;
        return Err(format!("Failed to flush file: {error}"));
    }
    drop(file);

    if downloaded != expected_size {
        remove_partial_download(&temp_path).await;
        return Err(format!(
            "Downloaded size mismatch: expected {expected_size} bytes, received {downloaded} bytes"
        ));
    }

    let actual_sha256 = format!("{:x}", hasher.finalize());
    if actual_sha256 != expected_sha256 {
        tracing::error!(
            expected_sha256,
            actual_sha256,
            "Downloaded model failed SHA-256 verification"
        );
        remove_partial_download(&temp_path).await;
        return Err("Downloaded model failed SHA-256 verification".to_string());
    }

    if let Err(error) = replace_model_file(&temp_path, &file_path).await {
        remove_partial_download(&temp_path).await;
        return Err(error);
    }

    let _ = on_progress.send(DownloadProgress {
        downloaded,
        total: expected_size,
        progress: 100,
    });

    tracing::info!(
        downloaded,
        sha256 = actual_sha256,
        "Model download verified and completed"
    );

    Ok(file_path)
}

#[cfg(test)]
mod tests {
    use super::{
        normalize_expected_sha256, replace_model_file, validate_model_asset_url,
        validate_model_destination, validate_model_download_url,
    };
    use std::path::PathBuf;

    #[test]
    fn normalizes_valid_sha256() {
        let uppercase = "C71F0CE00BEC95B07744E116345E33D8CBBE08CEF896382CF907BF4B51A2CD51";
        assert_eq!(
            normalize_expected_sha256(uppercase).unwrap(),
            uppercase.to_ascii_lowercase()
        );
    }

    #[test]
    fn restricts_model_asset_redirect_hosts() {
        assert!(validate_model_asset_url(
            &url::Url::parse("https://download.flashvoices.com/models/sense-voice-medium.onnx")
                .unwrap()
        )
        .is_ok());
        assert!(validate_model_asset_url(
            &url::Url::parse("https://huggingface.co/model").unwrap()
        )
        .is_ok());
        assert!(
            validate_model_asset_url(&url::Url::parse("https://example.com/model").unwrap())
                .is_err()
        );
    }

    #[test]
    fn rejects_invalid_sha256() {
        assert!(normalize_expected_sha256("too-short").is_err());
        assert!(normalize_expected_sha256(&"z".repeat(64)).is_err());
    }

    #[test]
    fn restricts_model_download_url() {
        let filename = "sense-voice-medium.onnx";
        assert!(validate_model_download_url(
            "https://flashvoices.com/api/downloads/sense-voice-medium.onnx?type=model",
            filename
        )
        .is_ok());
        assert!(validate_model_download_url(
            "http://flashvoices.com/api/downloads/model.onnx",
            "model.onnx"
        )
        .is_err());
        assert!(validate_model_download_url(
            "https://example.com/api/downloads/model.onnx",
            "model.onnx"
        )
        .is_err());
        assert!(validate_model_download_url(
            "https://flashvoices.com/api/downloads/another.onnx",
            filename
        )
        .is_err());
    }

    #[test]
    fn restricts_model_destination() {
        let app_data_dir = PathBuf::from("app-data");
        let valid = app_data_dir.join("models").join("model.onnx");
        let escaped = app_data_dir.join("models").join("..").join("model.onnx");
        let wrong_extension = app_data_dir.join("models").join("model.bin");

        assert!(validate_model_destination(&app_data_dir, &valid).is_ok());
        assert!(validate_model_destination(&app_data_dir, &escaped).is_err());
        assert!(validate_model_destination(&app_data_dir, &wrong_extension).is_err());
    }

    #[tokio::test]
    async fn replaces_an_existing_model_file() {
        let directory = tempfile::tempdir().unwrap();
        let destination = directory.path().join("model.onnx");
        let temporary = directory.path().join("model.onnx.temp");
        tokio::fs::write(&destination, b"corrupted").await.unwrap();
        tokio::fs::write(&temporary, b"verified").await.unwrap();

        replace_model_file(temporary.to_str().unwrap(), destination.to_str().unwrap())
            .await
            .unwrap();

        assert_eq!(tokio::fs::read(destination).await.unwrap(), b"verified");
        assert!(!temporary.exists());
    }

    #[tokio::test]
    async fn restores_the_existing_model_when_installation_fails() {
        let directory = tempfile::tempdir().unwrap();
        let destination = directory.path().join("model.onnx");
        let missing_temporary = directory.path().join("missing.temp");
        tokio::fs::write(&destination, b"current").await.unwrap();

        assert!(replace_model_file(
            missing_temporary.to_str().unwrap(),
            destination.to_str().unwrap(),
        )
        .await
        .is_err());
        assert_eq!(tokio::fs::read(destination).await.unwrap(), b"current");
    }
}

#[tauri::command]
#[specta::specta]
/// Plays an embedded sound for the requested dictation lifecycle event.
pub async fn play_sound_effect<R: tauri::Runtime>(
    _app: tauri::AppHandle<R>,
    sound_type: SoundEffectType,
) -> Result<(), String> {
    let audio_data = match sound_type {
        SoundEffectType::DictationStart => DICTATION_START_WAV,
        SoundEffectType::DictationStop => DICTATION_STOP_WAV,
    };

    std::thread::spawn(move || {
        if let Err(e) = play_audio_bytes(audio_data) {
            tracing::error!("Failed to play sound effect: {}", e);
        }
    });

    Ok(())
}

fn play_audio_bytes(data: &[u8]) -> Result<(), String> {
    let (_stream, stream_handle) = OutputStream::try_default().map_err(|e| e.to_string())?;

    let sink = Sink::try_new(&stream_handle).map_err(|e| e.to_string())?;

    let cursor = Cursor::new(data.to_vec());
    let source = Decoder::new(cursor).map_err(|e| e.to_string())?;

    sink.append(source);

    sink.sleep_until_end();

    Ok(())
}
