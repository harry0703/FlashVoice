#[cfg(target_os = "macos")]
use swift_rs::{swift, Bool, SRString};

#[cfg(target_os = "macos")]
swift!(fn _audio_capture_permission_granted() -> Bool);

#[cfg(target_os = "macos")]
swift!(fn _request_audio_capture_permission() -> Bool);

#[cfg(target_os = "macos")]
swift!(fn _reset_audio_capture_permission(bundle_id: SRString) -> Bool);

pub fn audio_capture_permission_granted() -> bool {
    #[cfg(target_os = "macos")]
    unsafe {
        _audio_capture_permission_granted()
    }

    #[cfg(not(target_os = "macos"))]
    true
}

pub fn request_audio_capture_permission() -> bool {
    #[cfg(target_os = "macos")]
    unsafe {
        _request_audio_capture_permission()
    }

    #[cfg(not(target_os = "macos"))]
    true
}

#[cfg(target_os = "macos")]
pub fn reset_audio_capture_permission(bundle_id: impl Into<SRString>) -> bool {
    unsafe { _reset_audio_capture_permission(bundle_id.into()) }
}

#[cfg(not(target_os = "macos"))]
pub fn reset_audio_capture_permission(_bundle_id: impl Into<String>) -> bool {
    true
}

#[cfg(target_os = "macos")]
swift!(fn _reset_microphone_permission(bundle_id: SRString) -> Bool);

#[cfg(target_os = "macos")]
swift!(fn _request_microphone_permission() -> Bool);

#[cfg(target_os = "macos")]
swift!(fn _microphone_permission_granted() -> Bool);

pub fn microphone_permission_granted() -> bool {
    #[cfg(target_os = "macos")]
    unsafe {
        _microphone_permission_granted()
    }

    #[cfg(not(target_os = "macos"))]
    true
}

pub fn request_microphone_permission() -> bool {
    #[cfg(target_os = "macos")]
    unsafe {
        _request_microphone_permission()
    }

    #[cfg(not(target_os = "macos"))]
    true
}

#[cfg(target_os = "macos")]
pub fn reset_microphone_permission(bundle_id: impl Into<SRString>) -> bool {
    unsafe { _reset_microphone_permission(bundle_id.into()) }
}

#[cfg(not(target_os = "macos"))]
pub fn reset_microphone_permission(_bundle_id: impl Into<String>) -> bool {
    true
}

#[cfg(target_os = "macos")]
swift!(fn _accessibility_permission_granted() -> Bool);

#[cfg(target_os = "macos")]
swift!(fn _request_accessibility_permission() -> Bool);

#[cfg(target_os = "macos")]
swift!(fn _open_accessibility_settings());

pub fn accessibility_permission_granted() -> bool {
    #[cfg(target_os = "macos")]
    unsafe {
        _accessibility_permission_granted()
    }

    #[cfg(not(target_os = "macos"))]
    true
}

pub fn request_accessibility_permission() -> bool {
    #[cfg(target_os = "macos")]
    unsafe {
        _request_accessibility_permission()
    }

    #[cfg(not(target_os = "macos"))]
    true
}

pub fn open_accessibility_settings() {
    #[cfg(target_os = "macos")]
    unsafe {
        _open_accessibility_settings()
    }

    #[cfg(not(target_os = "macos"))]
    {}
}
