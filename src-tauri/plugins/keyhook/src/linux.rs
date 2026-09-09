use crate::{KeyEventPayload, APP_HANDLE, IS_LISTENING, SHOULD_STOP};
use handy_keys::{Key, KeyboardListener, Modifiers};
use std::sync::atomic::Ordering;
use std::thread;
use std::time::Duration;
use tauri_specta::Event;

pub fn start_hook_thread() {
    thread::spawn(|| {
        tracing::info!("[keyhook-linux] starting handy-keys KeyboardListener thread");
        let listener = match KeyboardListener::new() {
            Ok(l) => l,
            Err(e) => {
                tracing::error!(
                    %e,
                    "[keyhook-linux] failed to create handy-keys KeyboardListener. Check if user is in 'input' group: sudo usermod -aG input $USER or configure udev rule"
                );
                IS_LISTENING.store(false, Ordering::SeqCst);
                return;
            }
        };

        while !SHOULD_STOP.load(Ordering::SeqCst) {
            match listener.recv_timeout(Duration::from_millis(100)) {
                Ok(event) => {
                    let event_type = if event.is_key_down { "down" } else { "up" };

                    // Determine keycode
                    let keycode = if let Some(key) = event.key {
                        map_key_to_name(key)
                    } else if let Some(m) = event.changed_modifier {
                        map_modifier_to_name(m)
                    } else {
                        None
                    };

                    if let Some(code_str) = keycode {
                        let payload = KeyEventPayload {
                            keycode: code_str,
                            raw_code: 0,
                            event_type: event_type.to_string(),
                        };

                        if let Ok(guard) = APP_HANDLE.lock() {
                            if let Some(app) = guard.as_ref() {
                                if let Err(err) = payload.emit(app) {
                                    tracing::error!(%err, "[keyhook-linux] failed to emit KeyEventPayload");
                                }
                            }
                        }
                    }
                }
                Err(handy_keys::Error::Timeout) => {
                    continue;
                }
                Err(e) => {
                    tracing::warn!(%e, "[keyhook-linux] handy-keys error in listener loop");
                    break;
                }
            }
        }
        IS_LISTENING.store(false, Ordering::SeqCst);
        tracing::info!("[keyhook-linux] handy-keys KeyboardListener thread stopped");
    });
}

pub fn stop_hook_thread() {
    tracing::debug!("[keyhook-linux] requested hook thread to stop");
}

fn map_key_to_name(key: Key) -> Option<String> {
    match key {
        Key::A => Some("A".to_string()),
        Key::B => Some("B".to_string()),
        Key::C => Some("C".to_string()),
        Key::D => Some("D".to_string()),
        Key::E => Some("E".to_string()),
        Key::F => Some("F".to_string()),
        Key::G => Some("G".to_string()),
        Key::H => Some("H".to_string()),
        Key::I => Some("I".to_string()),
        Key::J => Some("J".to_string()),
        Key::K => Some("K".to_string()),
        Key::L => Some("L".to_string()),
        Key::M => Some("M".to_string()),
        Key::N => Some("N".to_string()),
        Key::O => Some("O".to_string()),
        Key::P => Some("P".to_string()),
        Key::Q => Some("Q".to_string()),
        Key::R => Some("R".to_string()),
        Key::S => Some("S".to_string()),
        Key::T => Some("T".to_string()),
        Key::U => Some("U".to_string()),
        Key::V => Some("V".to_string()),
        Key::W => Some("W".to_string()),
        Key::X => Some("X".to_string()),
        Key::Y => Some("Y".to_string()),
        Key::Z => Some("Z".to_string()),
        Key::Num0 => Some("0".to_string()),
        Key::Num1 => Some("1".to_string()),
        Key::Num2 => Some("2".to_string()),
        Key::Num3 => Some("3".to_string()),
        Key::Num4 => Some("4".to_string()),
        Key::Num5 => Some("5".to_string()),
        Key::Num6 => Some("6".to_string()),
        Key::Num7 => Some("7".to_string()),
        Key::Num8 => Some("8".to_string()),
        Key::Num9 => Some("9".to_string()),
        Key::Space => Some("Space".to_string()),
        Key::Return => Some("Enter".to_string()),
        Key::Tab => Some("Tab".to_string()),
        Key::Escape => Some("Escape".to_string()),
        Key::Delete => Some("Backspace".to_string()),
        Key::ForwardDelete => Some("Delete".to_string()),
        Key::UpArrow => Some("ArrowUp".to_string()),
        Key::DownArrow => Some("ArrowDown".to_string()),
        Key::LeftArrow => Some("ArrowLeft".to_string()),
        Key::RightArrow => Some("ArrowRight".to_string()),
        Key::PageUp => Some("PageUp".to_string()),
        Key::PageDown => Some("PageDown".to_string()),
        Key::Home => Some("Home".to_string()),
        Key::End => Some("End".to_string()),
        Key::F1 => Some("F1".to_string()),
        Key::F2 => Some("F2".to_string()),
        Key::F3 => Some("F3".to_string()),
        Key::F4 => Some("F4".to_string()),
        Key::F5 => Some("F5".to_string()),
        Key::F6 => Some("F6".to_string()),
        Key::F7 => Some("F7".to_string()),
        Key::F8 => Some("F8".to_string()),
        Key::F9 => Some("F9".to_string()),
        Key::F10 => Some("F10".to_string()),
        Key::F11 => Some("F11".to_string()),
        Key::F12 => Some("F12".to_string()),
        Key::Minus => Some("-".to_string()),
        Key::Equal => Some("=".to_string()),
        Key::LeftBracket => Some("[".to_string()),
        Key::RightBracket => Some("]".to_string()),
        Key::Backslash => Some("\\".to_string()),
        Key::Semicolon => Some(";".to_string()),
        Key::Quote => Some("'".to_string()),
        Key::Comma => Some(",".to_string()),
        Key::Period => Some(".".to_string()),
        Key::Slash => Some("/".to_string()),
        Key::Grave => Some("`".to_string()),
        _ => None,
    }
}

fn map_modifier_to_name(m: Modifiers) -> Option<String> {
    if m.contains(Modifiers::CTRL_LEFT) {
        Some("LeftCtrl".to_string())
    } else if m.contains(Modifiers::CTRL_RIGHT) {
        Some("RightCtrl".to_string())
    } else if m.contains(Modifiers::SHIFT_LEFT) {
        Some("LeftShift".to_string())
    } else if m.contains(Modifiers::SHIFT_RIGHT) {
        Some("RightShift".to_string())
    } else if m.contains(Modifiers::OPT_LEFT) {
        Some("LeftAlt".to_string())
    } else if m.contains(Modifiers::OPT_RIGHT) {
        Some("RightAlt".to_string())
    } else if m.contains(Modifiers::CMD_LEFT) {
        Some("LeftWindows".to_string())
    } else if m.contains(Modifiers::CMD_RIGHT) {
        Some("RightWindows".to_string())
    } else if m.contains(Modifiers::FN) {
        Some("Fn".to_string())
    } else {
        None
    }
}
