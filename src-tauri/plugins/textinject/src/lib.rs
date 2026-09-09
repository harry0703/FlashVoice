use tauri::plugin::{Builder, TauriPlugin};

#[cfg(target_os = "windows")]
use std::mem::size_of;
#[cfg(target_os = "windows")]
use windows::Win32::UI::Input::KeyboardAndMouse::{
    SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYEVENTF_KEYUP, KEYEVENTF_UNICODE,
    VIRTUAL_KEY,
};

#[cfg(target_os = "macos")]
use core_graphics::event::{CGEvent, CGEventTapLocation};
#[cfg(target_os = "macos")]
use core_graphics::event_source::{CGEventSource, CGEventSourceStateID};

#[cfg(target_os = "linux")]
mod linux;

#[tauri::command]
#[specta::specta]
fn type_text(app: tauri::AppHandle, text: String) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        let _ = &app;
        let mut inputs = Vec::new();
        for ch in text.encode_utf16() {
            // Key down
            let input_down = INPUT {
                r#type: INPUT_KEYBOARD,
                Anonymous: INPUT_0 {
                    ki: KEYBDINPUT {
                        wVk: VIRTUAL_KEY(0),
                        wScan: ch,
                        dwFlags: KEYEVENTF_UNICODE,
                        time: 0,
                        dwExtraInfo: 0,
                    },
                },
            };
            inputs.push(input_down);

            // Key up
            let input_up = INPUT {
                r#type: INPUT_KEYBOARD,
                Anonymous: INPUT_0 {
                    ki: KEYBDINPUT {
                        wVk: VIRTUAL_KEY(0),
                        wScan: ch,
                        dwFlags: KEYEVENTF_UNICODE | KEYEVENTF_KEYUP,
                        time: 0,
                        dwExtraInfo: 0,
                    },
                },
            };
            inputs.push(input_up);
        }

        unsafe {
            let sent = SendInput(&inputs, size_of::<INPUT>() as i32);
            if sent != inputs.len() as u32 {
                return Err("Failed to send all input events".to_string());
            }
        }
        Ok(())
    }

    #[cfg(target_os = "macos")]
    {
        let _ = &app;
        let sanitized_text = text.replace(['\n', '\r'], " ");

        let source = CGEventSource::new(CGEventSourceStateID::Private)
            .map_err(|_| "Failed to create event source".to_string())?;
        let event = CGEvent::new_keyboard_event(source, 0, true)
            .map_err(|_| "Failed to create keyboard event".to_string())?;
        event.set_string(&sanitized_text);
        event.post(CGEventTapLocation::HID);
        Ok(())
    }

    #[cfg(target_os = "linux")]
    {
        linux::type_text_linux(&app, &text)
    }

    #[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "linux")))]
    {
        let _ = &app;
        Err("Unsupported platform".to_string())
    }
}

const PLUGIN_NAME: &str = "textinject";

fn make_specta_builder() -> tauri_specta::Builder<tauri::Wry> {
    tauri_specta::Builder::<tauri::Wry>::new()
        .plugin_name(PLUGIN_NAME)
        .commands(tauri_specta::collect_commands![type_text])
}

pub fn init() -> TauriPlugin<tauri::Wry> {
    let specta_builder = make_specta_builder();
    Builder::new(PLUGIN_NAME)
        .invoke_handler(specta_builder.invoke_handler())
        .build()
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn export_types() {
        make_specta_builder()
            .export(
                specta_typescript::Typescript::default()
                    .header("// @ts-nocheck\n\n")
                    .formatter(flashvoice_utils::format_generated_typescript)
                    .bigint(specta_typescript::BigIntExportBehavior::Number),
                "./js/bindings.gen.ts",
            )
            .unwrap()
    }
}
