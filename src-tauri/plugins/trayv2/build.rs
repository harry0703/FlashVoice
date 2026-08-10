const COMMANDS: &[&str] = &["ping", "set_locale", "get_locale"];

fn main() {
    tauri_plugin::Builder::new(COMMANDS).build();
}
