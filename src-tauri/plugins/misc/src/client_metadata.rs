use reqwest::header::{HeaderMap, HeaderName, HeaderValue};
use serde::{Deserialize, Serialize};
use std::sync::Mutex;
use tauri::{AppHandle, Runtime};
use tauri_plugin_store::StoreExt;
use uuid::Uuid;

const STORE_FILE_NAME: &str = "installation.json";
const STORE_KEY: &str = "identity";
const IDENTITY_SCHEMA_VERSION: u8 = 1;
const CLIENT_METADATA_VERSION: &str = "2";
const MAX_HEADER_VALUE_LENGTH: usize = 128;

const HEADER_CLIENT_VERSION: &str = "x-flashvoice-client-version";
const HEADER_INSTALL_ID: &str = "x-flashvoice-install-id";
const HEADER_APP_VERSION: &str = "x-flashvoice-app-version";
const HEADER_PLATFORM: &str = "x-flashvoice-platform";
const HEADER_OS_VERSION: &str = "x-flashvoice-os-version";
const HEADER_OS_LOCALE: &str = "x-flashvoice-os-locale";
const HEADER_OS_TIMEZONE: &str = "x-flashvoice-os-timezone";
const HEADER_CPU_ARCH: &str = "x-flashvoice-cpu-arch";
const HEADER_LANGUAGE: &str = "x-flashvoice-language";

// Update checks and model downloads may start concurrently during application startup. The store protects individual
// reads and writes but not the entire read-generate-write sequence, so serialize initialization to prevent one
// installation from receiving two UUIDs.
static INSTALLATION_IDENTITY_LOCK: Mutex<()> = Mutex::new(());

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct InstallationIdentity {
    schema_version: u8,
    install_id: String,
}

#[derive(Debug, Clone)]
struct ClientMetadata {
    install_id: String,
    app_version: String,
    platform: String,
    os_version: String,
    os_locale: String,
    os_timezone: String,
    cpu_arch: String,
    language: String,
}

impl ClientMetadata {
    fn collect<R: Runtime>(app: &AppHandle<R>, language: String) -> Result<Self, String> {
        let install_id = get_or_create_install_id(app)?;
        let system_info = flashvoice_utils::get_system_info();

        Ok(Self {
            install_id,
            app_version: app.package_info().version.to_string(),
            platform: system_info.platform,
            os_version: system_info.os_version,
            os_locale: system_info.locale,
            os_timezone: system_info.timezone,
            cpu_arch: system_info.cpu_arch,
            language,
        })
    }

    fn into_headers(self) -> HeaderMap {
        let mut headers = HeaderMap::new();
        insert_header(&mut headers, HEADER_CLIENT_VERSION, CLIENT_METADATA_VERSION);
        insert_header(&mut headers, HEADER_INSTALL_ID, &self.install_id);
        insert_header(&mut headers, HEADER_APP_VERSION, &self.app_version);
        insert_header(&mut headers, HEADER_PLATFORM, &self.platform);
        insert_header(&mut headers, HEADER_OS_VERSION, &self.os_version);
        insert_header(&mut headers, HEADER_OS_LOCALE, &self.os_locale);
        insert_header(&mut headers, HEADER_OS_TIMEZONE, &self.os_timezone);
        insert_header(&mut headers, HEADER_CPU_ARCH, &self.cpu_arch);
        insert_header(&mut headers, HEADER_LANGUAGE, &self.language);
        headers
    }
}

fn is_valid_install_id(value: &str) -> bool {
    let bytes = value.as_bytes();
    value.len() == 36
        && matches!(bytes.get(14), Some(b'1'..=b'8'))
        && matches!(bytes.get(19), Some(b'8' | b'9' | b'a' | b'b' | b'A' | b'B'))
        && Uuid::parse_str(value).is_ok()
}

fn get_or_create_install_id<R: Runtime>(app: &AppHandle<R>) -> Result<String, String> {
    let _guard = INSTALLATION_IDENTITY_LOCK
        .lock()
        .map_err(|_| "Installation identity lock is unavailable".to_string())?;
    // Preserve the file name, key, and JSON fields used by the former frontend implementation so existing
    // installations retain their identity after ownership moves to Rust.
    let store = app
        .store_builder(STORE_FILE_NAME)
        .disable_auto_save()
        .build()
        .map_err(|error| format!("Failed to open installation identity store: {error}"))?;

    if let Some(value) = store.get(STORE_KEY) {
        match serde_json::from_value::<InstallationIdentity>(value) {
            Ok(identity)
                if identity.schema_version == IDENTITY_SCHEMA_VERSION
                    && is_valid_install_id(&identity.install_id) =>
            {
                return Ok(identity.install_id);
            }
            _ => {
                tracing::warn!("Stored installation identity is invalid; generating a replacement")
            }
        }
    }

    let identity = InstallationIdentity {
        schema_version: IDENTITY_SCHEMA_VERSION,
        install_id: Uuid::new_v4().to_string(),
    };
    let serialized = serde_json::to_value(&identity)
        .map_err(|error| format!("Failed to serialize installation identity: {error}"))?;
    store.set(STORE_KEY, serialized);
    if let Err(error) = store.save() {
        // Remove an in-memory-only value after a failed save. Using it would make the identifier appear stable for the
        // current process even though it would change after the next restart.
        store.delete(STORE_KEY);
        return Err(format!("Failed to save installation identity: {error}"));
    }

    tracing::info!("Created a new installation identity");
    Ok(identity.install_id)
}

fn insert_header(headers: &mut HeaderMap, name: &'static str, value: &str) {
    let normalized = value.trim();
    if normalized.is_empty() {
        return;
    }
    if normalized.len() > MAX_HEADER_VALUE_LENGTH {
        tracing::warn!(
            header = name,
            "Client metadata header value is too long; omitting it"
        );
        return;
    }

    match HeaderValue::from_str(normalized) {
        Ok(value) => {
            headers.insert(HeaderName::from_static(name), value);
        }
        Err(error) => tracing::warn!(
            header = name,
            error = %error,
            "Client metadata header value is invalid; omitting it"
        ),
    }
}

/// Builds client metadata in Rust for anonymous installation statistics.
///
/// Identity or system-information failures must not block update checks or model downloads, so this function records
/// a diagnostic warning and returns an empty header map when metadata is unavailable.
pub(crate) fn request_headers<R: Runtime>(app: &AppHandle<R>, language: String) -> HeaderMap {
    match ClientMetadata::collect(app, language) {
        Ok(metadata) => metadata.into_headers(),
        Err(error) => {
            tracing::warn!(error = %error, "Client metadata is unavailable; continuing without metadata headers");
            HeaderMap::new()
        }
    }
}

/// Converts the native header map into the standard key-value list accepted by the Tauri updater.
///
/// Conversion occurs only at the IPC boundary; Rust remains the sole owner of header names and construction rules.
pub(crate) fn update_request_headers<R: Runtime>(
    app: &AppHandle<R>,
    language: String,
) -> Vec<(String, String)> {
    request_headers(app, language)
        .iter()
        .filter_map(|(name, value)| {
            value
                .to_str()
                .ok()
                .map(|value| (name.as_str().to_string(), value.to_string()))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::{
        is_valid_install_id, ClientMetadata, InstallationIdentity, HEADER_APP_VERSION,
        HEADER_CLIENT_VERSION, HEADER_INSTALL_ID, HEADER_LANGUAGE, HEADER_OS_VERSION,
        IDENTITY_SCHEMA_VERSION, MAX_HEADER_VALUE_LENGTH,
    };

    fn complete_metadata() -> ClientMetadata {
        ClientMetadata {
            install_id: "019c0b3d-a9ef-7d11-89a3-d5ea10df4001".to_string(),
            app_version: "1.4.4".to_string(),
            platform: "macos".to_string(),
            os_version: "macOS 15.6.1".to_string(),
            os_locale: "zh-CN".to_string(),
            os_timezone: "Asia/Shanghai".to_string(),
            cpu_arch: "aarch64".to_string(),
            language: "zh".to_string(),
        }
    }

    #[test]
    fn builds_complete_v2_metadata_headers() {
        let headers = complete_metadata().into_headers();

        assert_eq!(headers.len(), 9);
        assert_eq!(headers[HEADER_CLIENT_VERSION], "2");
        assert_eq!(
            headers[HEADER_INSTALL_ID],
            "019c0b3d-a9ef-7d11-89a3-d5ea10df4001"
        );
        assert_eq!(headers[HEADER_APP_VERSION], "1.4.4");
        assert_eq!(headers[HEADER_OS_VERSION], "macOS 15.6.1");
        assert_eq!(headers[HEADER_LANGUAGE], "zh");
    }

    #[test]
    fn omits_empty_invalid_and_oversized_optional_values() {
        let mut metadata = complete_metadata();
        metadata.language = "  ".to_string();
        metadata.os_version = "line one\nline two".to_string();
        metadata.app_version = "x".repeat(MAX_HEADER_VALUE_LENGTH + 1);

        let headers = metadata.into_headers();

        assert!(!headers.contains_key(HEADER_LANGUAGE));
        assert!(!headers.contains_key(HEADER_OS_VERSION));
        assert!(!headers.contains_key(HEADER_APP_VERSION));
        assert_eq!(headers[HEADER_CLIENT_VERSION], "2");
        assert!(headers.contains_key(HEADER_INSTALL_ID));
    }

    #[test]
    fn accepts_supported_uuid_versions_and_rejects_malformed_ids() {
        assert!(is_valid_install_id("019c0b3d-a9ef-7d11-89a3-d5ea10df4001"));
        assert!(is_valid_install_id("8f14e45f-ea7c-4d12-a76d-123456789abc"));
        assert!(!is_valid_install_id("hardware-derived"));
        assert!(!is_valid_install_id("00000000-0000-0000-0000-000000000000"));
    }

    #[test]
    fn preserves_the_existing_frontend_store_schema() {
        let existing = serde_json::json!({
            "schemaVersion": 1,
            "installId": "019c0b3d-a9ef-7d11-89a3-d5ea10df4001"
        });
        let identity: InstallationIdentity = serde_json::from_value(existing.clone()).unwrap();

        assert_eq!(identity.schema_version, IDENTITY_SCHEMA_VERSION);
        assert_eq!(identity.install_id, "019c0b3d-a9ef-7d11-89a3-d5ea10df4001");
        assert_eq!(serde_json::to_value(identity).unwrap(), existing);
    }
}
