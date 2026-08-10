const COMMANDS: &[&str] = &["transcribe", "cancel_transcription"];

fn main() {
    tauri_plugin::Builder::new(COMMANDS)
        .android_path("android")
        .ios_path("ios")
        .build();
}
