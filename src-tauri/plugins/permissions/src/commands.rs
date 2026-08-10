use serde::{Deserialize, Serialize};
use specta::Type;

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
/// Snapshot of the permissions required by FlashVoice desktop features.
pub struct PermissionsStatus {
    /// Microphone capture permission.
    pub microphone: bool,
    /// System-audio capture permission on macOS 14.2 and later.
    pub system_audio: bool,
    /// Accessibility permission used by global shortcuts and text injection.
    pub accessibility: bool,
}

#[tauri::command]
#[specta::specta]
/// Returns whether the application is running on macOS.
pub fn is_macos() -> bool {
    cfg!(target_os = "macos")
}

#[tauri::command]
#[specta::specta]
/// Checks microphone permission without prompting the user.
pub async fn check_microphone_permission() -> bool {
    #[cfg(target_os = "macos")]
    {
        tcc::microphone_permission_granted()
    }

    #[cfg(not(target_os = "macos"))]
    {
        true
    }
}

#[tauri::command]
#[specta::specta]
/// Requests microphone permission where the operating system supports a prompt.
pub async fn request_microphone_permission() -> bool {
    #[cfg(target_os = "macos")]
    {
        tracing::info!("[permissions] requesting microphone permission");
        if tcc::request_microphone_permission() {
            tracing::info!("[permissions] microphone permission is already granted");
            return true;
        }

        // The native request is intentionally non-blocking so macOS can present its authorization dialog. Polling
        // yields to the runtime and lets the UI update immediately after the user makes a choice.
        for _ in 0..300 {
            if tcc::microphone_permission_granted() {
                tracing::info!("[permissions] microphone permission granted");
                return true;
            }
            tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;
        }

        tracing::warn!("[permissions] microphone permission request timed out or was denied");
        false
    }

    #[cfg(not(target_os = "macos"))]
    {
        true
    }
}

#[tauri::command]
#[specta::specta]
/// Opens the operating system's microphone privacy settings when supported.
pub async fn open_microphone_settings() {
    #[cfg(target_os = "macos")]
    {
        let _ = std::process::Command::new("open")
            .arg("x-apple.systempreferences:com.apple.preference.security?Privacy_Microphone")
            .spawn();
    }
}

#[tauri::command]
#[specta::specta]
/// Checks system-audio capture permission without prompting the user.
pub async fn check_system_audio_permission() -> bool {
    #[cfg(target_os = "macos")]
    {
        tcc::audio_capture_permission_granted()
    }

    #[cfg(not(target_os = "macos"))]
    {
        true
    }
}

#[tauri::command]
#[specta::specta]
/// Requests system-audio capture permission where the operating system supports a prompt.
pub async fn request_system_audio_permission() -> bool {
    #[cfg(target_os = "macos")]
    {
        tracing::info!("[permissions] requesting system-audio permission");
        if tcc::request_audio_capture_permission() {
            tracing::info!("[permissions] system-audio permission is already granted");
            return true;
        }

        // The native request is non-blocking so macOS can display the consent sheet. Polling keeps the command
        // responsive and returns the final state after the user accepts or rejects the request.
        for _ in 0..300 {
            if tcc::audio_capture_permission_granted() {
                tracing::info!("[permissions] system-audio permission granted");
                return true;
            }
            tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;
        }

        tracing::warn!("[permissions] system-audio permission request timed out or was denied");
        false
    }

    #[cfg(not(target_os = "macos"))]
    {
        true
    }
}

#[tauri::command]
#[specta::specta]
/// Opens the operating system's system-audio privacy settings when supported.
pub async fn open_system_audio_settings() {
    #[cfg(target_os = "macos")]
    {
        let _ = std::process::Command::new("open")
            .arg("x-apple.systempreferences:com.apple.preference.security?Privacy_AudioCapture")
            .spawn();
    }
}

#[tauri::command]
#[specta::specta]
/// Checks Accessibility permission without prompting the user.
pub async fn check_accessibility_permission() -> bool {
    #[cfg(target_os = "macos")]
    {
        tcc::accessibility_permission_granted()
    }

    #[cfg(not(target_os = "macos"))]
    {
        true
    }
}

#[tauri::command]
#[specta::specta]
/// Requests Accessibility permission where the operating system supports a prompt.
pub async fn request_accessibility_permission() -> bool {
    #[cfg(target_os = "macos")]
    {
        tcc::request_accessibility_permission()
    }

    #[cfg(not(target_os = "macos"))]
    {
        true
    }
}

#[tauri::command]
#[specta::specta]
/// Opens the operating system's Accessibility privacy settings when supported.
pub async fn open_accessibility_settings() {
    #[cfg(target_os = "macos")]
    {
        tcc::open_accessibility_settings()
    }
}

#[tauri::command]
#[specta::specta]
/// Returns a current snapshot of all permissions used by the application.
pub async fn get_all_permissions_status() -> PermissionsStatus {
    PermissionsStatus {
        microphone: check_microphone_permission().await,
        system_audio: check_system_audio_permission().await,
        accessibility: check_accessibility_permission().await,
    }
}
