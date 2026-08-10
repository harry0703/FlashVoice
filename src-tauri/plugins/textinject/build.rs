const COMMANDS: &[&str] = &["type_text"];

fn main() {
    tauri_plugin::Builder::new(COMMANDS).build();
}
