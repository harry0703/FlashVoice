// Portions of this implementation are derived from Handy (https://github.com/cjpais/handy)
// Copyright (c) 2025 CJ Pais, licensed under the MIT License.

use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::OnceLock;
use std::time::Duration;
use tauri_plugin_clipboard_manager::ClipboardExt;
use tracing::{info, warn};

/// Check if using the Wayland display server protocol
pub fn is_wayland() -> bool {
    std::env::var("WAYLAND_DISPLAY").is_ok()
        || std::env::var("XDG_SESSION_TYPE")
            .map(|v| v.to_lowercase() == "wayland")
            .unwrap_or(false)
}

/// Check if running on KDE Plasma desktop environment
pub fn is_kde_plasma() -> bool {
    std::env::var("XDG_CURRENT_DESKTOP")
        .map(|v| v.to_uppercase().contains("KDE"))
        .unwrap_or(false)
        || std::env::var("KDE_SESSION_VERSION").is_ok()
}

/// Check if running on KDE Plasma with Wayland
pub fn is_kde_wayland() -> bool {
    is_wayland() && is_kde_plasma()
}

/// Check if running on GNOME desktop environment
pub fn is_gnome() -> bool {
    std::env::var("XDG_CURRENT_DESKTOP")
        .map(|v| v.to_uppercase().contains("GNOME"))
        .unwrap_or(false)
}

/// Check if running on GNOME with Wayland
pub fn is_gnome_wayland() -> bool {
    is_wayland() && is_gnome()
}

/// Check if a binary command is available in PATH
fn is_command_available(cmd: &str) -> bool {
    Command::new("which")
        .arg(cmd)
        .output()
        .map(|output| output.status.success())
        .unwrap_or(false)
}

pub fn is_wtype_available() -> bool {
    is_command_available("wtype")
}

pub fn is_ydotool_available() -> bool {
    is_command_available("ydotool")
}

pub fn is_xdotool_available() -> bool {
    is_command_available("xdotool")
}

pub fn is_wl_copy_available() -> bool {
    is_command_available("wl-copy")
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum YdotoolKeySyntax {
    Symbolic,
    RawKeycodes,
}

const YDOTOOL_UNKNOWN_HELP_FALLBACK: YdotoolKeySyntax = YdotoolKeySyntax::RawKeycodes;
static YDOTOOL_KEY_SYNTAX: OnceLock<YdotoolKeySyntax> = OnceLock::new();

/// Prepares a Command for ydotool, automatically detecting daemon socket if not already set.
fn prepare_ydotool_command(args: &[&str]) -> Command {
    let mut cmd = Command::new("ydotool");
    cmd.args(args);

    if std::env::var_os("YDOTOOL_SOCKET").is_none() {
        // 1. Check NixOS systemd service path
        if Path::new("/run/ydotoold/socket").exists() {
            cmd.env("YDOTOOL_SOCKET", "/run/ydotoold/socket");
        } else if let Ok(runtime_dir) = std::env::var("XDG_RUNTIME_DIR") {
            // 2. Check standard user runtime path
            let user_sock = Path::new(&runtime_dir).join(".ydotool_socket");
            if user_sock.exists() {
                cmd.env("YDOTOOL_SOCKET", user_sock);
            }
        }
    }

    cmd
}

/// Classifies `ydotool key --help` output without relying on version or distro metadata.
fn classify_ydotool_key_syntax(help: &str) -> Option<YdotoolKeySyntax> {
    let help = help.to_ascii_lowercase();

    if help.contains("syntax: <keycode>:<pressed>")
        || help.contains("[keycodes]")
        || help.contains("using raw keycodes")
    {
        Some(YdotoolKeySyntax::RawKeycodes)
    } else if help.contains("separated by plus (+)")
        || (help.contains("<key sequence>") && help.contains("alt+r"))
    {
        Some(YdotoolKeySyntax::Symbolic)
    } else {
        None
    }
}

/// Detects and caches a recognized ydotool key syntax.
fn detect_ydotool_key_syntax() -> YdotoolKeySyntax {
    if let Some(syntax) = YDOTOOL_KEY_SYNTAX.get() {
        return *syntax;
    }

    match prepare_ydotool_command(&["key", "--help"]).output() {
        Ok(output) => {
            let mut help = String::from_utf8_lossy(&output.stdout).into_owned();
            if !help.is_empty() && !output.stderr.is_empty() {
                help.push('\n');
            }
            help.push_str(&String::from_utf8_lossy(&output.stderr));

            if let Some(syntax) = classify_ydotool_key_syntax(&help) {
                *YDOTOOL_KEY_SYNTAX.get_or_init(|| {
                    info!("Detected ydotool key syntax: {:?}", syntax);
                    syntax
                })
            } else {
                warn!(
                    "Could not recognize ydotool key --help output (exit status {:?}); using raw-keycode syntax",
                    output.status.code()
                );
                YDOTOOL_UNKNOWN_HELP_FALLBACK
            }
        }
        Err(error) => {
            warn!(
                "Could not query ydotool key syntax: {}; using raw-keycode syntax",
                error
            );
            YDOTOOL_UNKNOWN_HELP_FALLBACK
        }
    }
}

/// Write text to clipboard via wl-copy (Wayland clipboard tool).
/// Uses Stdio::null() to avoid blocking on repeated calls — wl-copy forks a
/// daemon that inherits piped fds, causing read_to_end to hang indefinitely.
fn write_clipboard_via_wl_copy(text: &str) -> Result<(), String> {
    let status = Command::new("wl-copy")
        .arg("--")
        .arg(text)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map_err(|e| format!("Failed to execute wl-copy: {}", e))?;

    if !status.success() {
        return Err("wl-copy failed".into());
    }

    Ok(())
}

/// Write text to the system clipboard using the best available method.
fn write_text_to_clipboard(app: &tauri::AppHandle, text: &str) -> Result<(), String> {
    if is_wayland() && is_wl_copy_available() {
        info!("Using wl-copy for clipboard write on Wayland");
        return write_clipboard_via_wl_copy(text);
    }

    app.clipboard()
        .write_text(text)
        .map_err(|e| format!("Failed to write to clipboard: {}", e))
}

/// Read text from the system clipboard.
fn read_text_from_clipboard(app: &tauri::AppHandle) -> Option<String> {
    app.clipboard().read_text().ok().filter(|t| !t.is_empty())
}

/// Send Ctrl+V key combination via ydotool.
fn send_paste_via_ydotool() -> Result<(), String> {
    let syntax = detect_ydotool_key_syntax();
    let args: &[&str] = match syntax {
        YdotoolKeySyntax::Symbolic => &["key", "ctrl+v"],
        // 29: KEY_LEFTCTRL, 47: KEY_V, -d 12 ensures keys are held long enough for compositor registration
        YdotoolKeySyntax::RawKeycodes => &["key", "-d", "12", "29:1", "47:1", "47:0", "29:0"],
    };

    let output = prepare_ydotool_command(args)
        .output()
        .map_err(|e| format!("Failed to execute ydotool: {}", e))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        warn!(
            "ydotool paste failed (exit {:?}): {}",
            output.status.code(),
            stderr.trim()
        );
        return Err(format!("ydotool paste failed: {}", stderr.trim()));
    }

    info!("ydotool paste command completed successfully");
    Ok(())
}

/// Send Ctrl+V key combination via wtype on Wayland.
fn send_paste_via_wtype() -> Result<(), String> {
    let output = Command::new("wtype")
        .args(["-M", "ctrl", "-k", "v", "-m", "ctrl"])
        .output()
        .map_err(|e| format!("Failed to execute wtype: {}", e))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!("wtype paste failed: {}", stderr.trim()));
    }

    Ok(())
}

/// Send Ctrl+V key combination via xdotool on X11.
fn send_paste_via_xdotool() -> Result<(), String> {
    let output = Command::new("xdotool")
        .args(["key", "--clearmodifiers", "ctrl+v"])
        .output()
        .map_err(|e| format!("Failed to execute xdotool: {}", e))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!("xdotool paste failed: {}", stderr.trim()));
    }

    Ok(())
}

/// Attempts to send Ctrl+V key combination using available Linux tools.
fn send_paste_key_combo() -> Result<(), String> {
    if is_wayland() {
        // Note: wtype doesn't work on KDE or GNOME/Mutter (protocol not implemented)
        if !is_kde_wayland() && !is_gnome_wayland() && is_wtype_available() {
            info!("Using wtype for paste key combo");
            return send_paste_via_wtype();
        }
        if is_ydotool_available() {
            info!("Using ydotool for paste key combo");
            return send_paste_via_ydotool();
        }
        if is_xdotool_available() {
            // Some Wayland compositors support XWayland focus
            info!("Falling back to xdotool for paste key combo");
            return send_paste_via_xdotool();
        }
    } else {
        // X11: prefer xdotool, then ydotool
        if is_xdotool_available() {
            info!("Using xdotool for paste key combo");
            return send_paste_via_xdotool();
        }
        if is_ydotool_available() {
            info!("Using ydotool for paste key combo");
            return send_paste_via_ydotool();
        }
    }

    Err("No supported key injection tool found on Linux. Please install and enable ydotool or xdotool.".to_string())
}

/// Types text into active window by copying text to clipboard, sending Ctrl+V,
/// and safely restoring previous clipboard content in the background.
pub fn type_text_linux(app: &tauri::AppHandle, text: &str) -> Result<(), String> {
    let saved_text = read_text_from_clipboard(app);

    // Write text to clipboard first
    write_text_to_clipboard(app, text)?;

    // Short pause for clipboard to populate and window focus/key release to settle
    std::thread::sleep(Duration::from_millis(100));

    // Send paste shortcut
    let paste_result = send_paste_key_combo();

    // Safely restore previous clipboard in a background thread after the target application
    // has completed reading the Wayland pipe (safe 1000ms delay avoids race conditions).
    if paste_result.is_ok() {
        if let Some(orig) = saved_text {
            if !orig.is_empty() && orig != text {
                let app_clone = app.clone();
                std::thread::spawn(move || {
                    std::thread::sleep(Duration::from_millis(1000));
                    let _ = write_text_to_clipboard(&app_clone, &orig);
                });
            }
        }
    }

    paste_result
}
