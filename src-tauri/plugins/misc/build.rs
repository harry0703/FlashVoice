const COMMANDS: &[&str] = &[
    "get_app_info",
    "get_update_request_headers",
    "download_file",
    "play_sound_effect",
];

fn main() {
    tauri_plugin::Builder::new(COMMANDS).build();
}
