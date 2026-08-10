const COMMANDS: &[&str] = &[
    "load_model",
    "start_session",
    "stop_session",
    "pause_session",
    "resume_session",
    "get_state",
];

fn main() {
    tauri_plugin::Builder::new(COMMANDS).build();
}
