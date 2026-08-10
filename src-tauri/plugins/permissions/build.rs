const COMMANDS: &[&str] = &[
    "check_microphone_permission",
    "check_system_audio_permission",
    "check_accessibility_permission",
    "request_microphone_permission",
    "request_system_audio_permission",
    "request_accessibility_permission",
    "open_microphone_settings",
    "open_system_audio_settings",
    "open_accessibility_settings",
    "get_all_permissions_status",
    "is_macos",
];

fn main() {
    tauri_plugin::Builder::new(COMMANDS).build();
}
