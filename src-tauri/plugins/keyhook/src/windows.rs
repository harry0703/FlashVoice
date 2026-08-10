use crate::{KeyEventPayload, APP_HANDLE, IS_LISTENING, SHOULD_STOP};
use lazy_static::lazy_static;
use std::sync::atomic::Ordering;
use std::sync::mpsc::{channel, Sender};
use std::sync::Mutex;
use tauri_specta::Event;
use windows::Win32::{
    Devices::HumanInterfaceDevice::{HID_USAGE_GENERIC_KEYBOARD, HID_USAGE_PAGE_GENERIC},
    Foundation::{HWND, LPARAM, LRESULT, WPARAM},
    System::Threading::{GetCurrentThread, SetThreadPriority, THREAD_PRIORITY_TIME_CRITICAL},
    UI::{
        Input::{
            GetRawInputData, RegisterRawInputDevices, HRAWINPUT, RAWINPUT, RAWINPUTDEVICE,
            RAWINPUTHEADER, RIDEV_INPUTSINK, RID_INPUT, RIM_TYPEKEYBOARD,
        },
        WindowsAndMessaging::{
            CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GetMessageW,
            PostMessageW, RegisterClassW, CS_HREDRAW, CS_VREDRAW, CW_USEDEFAULT, HWND_MESSAGE, MSG,
            RI_KEY_BREAK, WM_DESTROY, WM_INPUT, WM_QUIT, WNDCLASSW, WS_OVERLAPPEDWINDOW,
        },
    },
};

static mut RAW_INPUT_HWND: HWND = HWND(0);

#[derive(Clone)]
struct WindowsKeyEvent {
    keycode: String,
    raw_code: u32,
    event_type: String,
}

lazy_static! {
    static ref WIN_EVENT_SENDER: Mutex<Option<Sender<WindowsKeyEvent>>> = Mutex::new(None);
}

unsafe extern "system" fn raw_input_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_INPUT => {
            let mut size: u32 = 0;

            GetRawInputData(
                HRAWINPUT(lparam.0),
                RID_INPUT,
                None,
                &mut size,
                std::mem::size_of::<RAWINPUTHEADER>() as u32,
            );

            if size > 0 {
                let mut buffer = vec![0u8; size as usize];
                let result = GetRawInputData(
                    HRAWINPUT(lparam.0),
                    RID_INPUT,
                    Some(buffer.as_mut_ptr() as *mut _),
                    &mut size,
                    std::mem::size_of::<RAWINPUTHEADER>() as u32,
                );

                if result == size {
                    let raw_input = &*(buffer.as_ptr() as *const RAWINPUT);

                    if raw_input.header.dwType == RIM_TYPEKEYBOARD.0 {
                        let keyboard = &raw_input.data.keyboard;
                        let vk = keyboard.VKey;
                        let scan_code = keyboard.MakeCode;
                        let flags = keyboard.Flags;

                        let event_type = if (flags & (RI_KEY_BREAK as u16)) != 0 {
                            "up"
                        } else {
                            "down"
                        };

                        const RI_KEY_E0: u16 = 0x02;
                        let is_extended = (flags & RI_KEY_E0) != 0;

                        let (key_name, mapped_vk) = match vk as u32 {
                            0x11 => {
                                if is_extended {
                                    ("RightCtrl", 0xA3u32)
                                } else {
                                    ("LeftCtrl", 0xA2u32)
                                }
                            }
                            0x10 => {
                                if scan_code == 54 {
                                    ("RightShift", 0xA1u32)
                                } else {
                                    ("LeftShift", 0xA0u32)
                                }
                            }
                            0x12 => {
                                if is_extended {
                                    ("RightAlt", 0xA5u32)
                                } else {
                                    ("LeftAlt", 0xA4u32)
                                }
                            }
                            0xA4 => ("LeftAlt", 0xA4u32), // VK_LMENU (164)
                            0xA5 => ("RightAlt", 0xA5u32), // VK_RMENU (165)
                            0xA2 => ("LeftCtrl", 0xA2u32), // VK_LCONTROL (162)
                            0xA3 => ("RightCtrl", 0xA3u32), // VK_RCONTROL (163)
                            0xA0 => ("LeftShift", 0xA0u32), // VK_LSHIFT (160)
                            0xA1 => ("RightShift", 0xA1u32), // VK_RSHIFT (161)
                            0x5B => ("LeftWindows", 0x5Bu32), // VK_LWIN (91)
                            0x5C => ("RightWindows", 0x5Cu32), // VK_RWIN (92)
                            // Function Keys (VK_F1 - VK_F12)
                            0x70 => ("F1", 0x70u32),  // VK_F1 (112)
                            0x71 => ("F2", 0x71u32),  // VK_F2 (113)
                            0x72 => ("F3", 0x72u32),  // VK_F3 (114)
                            0x73 => ("F4", 0x73u32),  // VK_F4 (115)
                            0x74 => ("F5", 0x74u32),  // VK_F5 (116)
                            0x75 => ("F6", 0x75u32),  // VK_F6 (117)
                            0x76 => ("F7", 0x76u32),  // VK_F7 (118)
                            0x77 => ("F8", 0x77u32),  // VK_F8 (119)
                            0x78 => ("F9", 0x78u32),  // VK_F9 (120)
                            0x79 => ("F10", 0x79u32), // VK_F10 (121)
                            0x7A => ("F11", 0x7Au32), // VK_F11 (122)
                            0x7B => ("F12", 0x7Bu32), // VK_F12 (123)
                            _ => ("Other", vk as u32),
                        };

                        if let Ok(guard) = WIN_EVENT_SENDER.try_lock() {
                            if let Some(sender) = guard.as_ref() {
                                let _ = sender.send(WindowsKeyEvent {
                                    keycode: key_name.to_string(),
                                    raw_code: mapped_vk,
                                    event_type: event_type.to_string(),
                                });
                            }
                        }
                    }
                }
            }
            LRESULT(0)
        }
        WM_DESTROY => LRESULT(0),
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

pub fn start_hook_thread() {
    let (sender, receiver) = channel::<WindowsKeyEvent>();

    if let Ok(mut guard) = WIN_EVENT_SENDER.lock() {
        *guard = Some(sender);
    }

    std::thread::spawn(move || loop {
        match receiver.recv_timeout(std::time::Duration::from_millis(100)) {
            Ok(event) => {
                if let Ok(guard) = APP_HANDLE.lock() {
                    if let Some(app) = guard.as_ref() {
                        let _ = KeyEventPayload {
                            keycode: event.keycode,
                            raw_code: event.raw_code,
                            event_type: event.event_type,
                        }
                        .emit(app);
                    }
                }
            }
            Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {
                if SHOULD_STOP.load(Ordering::SeqCst) {
                    break;
                }
            }
            Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => {
                break;
            }
        }
    });

    std::thread::spawn(|| unsafe {
        let current_thread = GetCurrentThread();
        let _ = SetThreadPriority(current_thread, THREAD_PRIORITY_TIME_CRITICAL);
        tracing::debug!("Shortcut listener thread promoted to real-time priority");

        let class_name_str = "RawInputKeyboardClass\0";
        let class_name: Vec<u16> = class_name_str.encode_utf16().collect();

        let wnd_class = WNDCLASSW {
            style: CS_HREDRAW | CS_VREDRAW,
            lpfnWndProc: Some(raw_input_wnd_proc),
            hInstance: windows::Win32::Foundation::HINSTANCE(0),
            lpszClassName: windows::core::PCWSTR(class_name.as_ptr()),
            ..Default::default()
        };

        let atom = RegisterClassW(&wnd_class);
        if atom == 0 {
            tracing::error!("Failed to register the shortcut listener window class");
            IS_LISTENING.store(false, Ordering::SeqCst);
            return;
        }
        tracing::debug!(atom, "Shortcut listener window class registered");

        let hwnd = CreateWindowExW(
            Default::default(),
            windows::core::PCWSTR(class_name.as_ptr()),
            windows::core::PCWSTR::null(),
            WS_OVERLAPPEDWINDOW,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            HWND_MESSAGE,
            None,
            None,
            None,
        );

        if hwnd.0 == 0 {
            tracing::error!("Failed to create the shortcut listener message window");
            IS_LISTENING.store(false, Ordering::SeqCst);
            return;
        }

        RAW_INPUT_HWND = hwnd;
        tracing::debug!("Shortcut listener message window created");

        let raw_input_device = RAWINPUTDEVICE {
            usUsagePage: HID_USAGE_PAGE_GENERIC,
            usUsage: HID_USAGE_GENERIC_KEYBOARD,
            dwFlags: RIDEV_INPUTSINK,
            hwndTarget: hwnd,
        };

        let result = RegisterRawInputDevices(
            &[raw_input_device],
            std::mem::size_of::<RAWINPUTDEVICE>() as u32,
        );

        if result.is_err() {
            tracing::error!(error = ?result.err(), "Failed to register the keyboard Raw Input device");
            let _ = DestroyWindow(hwnd);
            IS_LISTENING.store(false, Ordering::SeqCst);
            return;
        }
        tracing::debug!("Keyboard Raw Input device registered");

        let mut msg = MSG::default();
        let mut msg_count: u64 = 0;
        tracing::debug!("Shortcut Raw Input message loop started");

        loop {
            let ret = GetMessageW(&mut msg, HWND(0), 0, 0);

            msg_count += 1;

            if ret.0 == 0 || ret.0 == -1 {
                tracing::debug!(
                    result = ret.0,
                    message_count = msg_count,
                    "Shortcut Raw Input message loop ended"
                );
                break;
            }

            DispatchMessageW(&msg);
        }

        let _ = DestroyWindow(hwnd);
        RAW_INPUT_HWND = HWND(0);
        tracing::debug!("Shortcut Raw Input resources released");

        IS_LISTENING.store(false, Ordering::SeqCst);

        if let Ok(mut guard) = WIN_EVENT_SENDER.lock() {
            *guard = None;
        }
    });
}

pub fn stop_hook_thread() {
    unsafe {
        if RAW_INPUT_HWND.0 != 0 {
            let _ = PostMessageW(RAW_INPUT_HWND, WM_QUIT, WPARAM(0), LPARAM(0));
            tracing::debug!("Requested the shortcut Raw Input message loop to stop");
        }
    }

    if let Ok(mut guard) = WIN_EVENT_SENDER.lock() {
        *guard = None;
    }
}
