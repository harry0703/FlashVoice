const COMMANDS: &[&str] = &[
    "window_show",
    "window_hide",
    "window_destroy",
    "window_position",
    "window_get_floating",
    "window_set_floating",
    "window_is_visible",
    "window_resize_default",
    "window_minimize",
    "window_maximize",
    "window_unmaximize",
    "window_close",
    "window_is_maximized",
    "window_restore_state",
    "window_save_state",
];

fn main() {
    tauri_plugin::Builder::new(COMMANDS).build();
}
