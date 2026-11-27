use crate::platform::{clamp_popup_position, PasteOutcome, PlatformEvent, APP_ICON_PNG};
use arboard::Clipboard;
use std::path::PathBuf;
use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::mpsc::UnboundedSender;
use tray_icon::menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem};
use tray_icon::{Icon, MouseButton, TrayIconBuilder, TrayIconEvent};
use windows_sys::Win32::Foundation::POINT;
use windows_sys::Win32::Graphics::Gdi::{
    GetMonitorInfoW, MonitorFromPoint, MONITORINFO, MONITOR_DEFAULTTONEAREST,
};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYEVENTF_KEYUP, VK_CONTROL, VK_MENU,
    VK_TAB,
};
use windows_sys::Win32::UI::WindowsAndMessaging::GetCursorPos;
use winreg::enums::HKEY_CURRENT_USER;
use winreg::RegKey;

fn send_key_combo(modifier_vk: u16, key_vk: u16) {
    let make_input = |vk: u16, flags: u32| INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: vk,
                wScan: 0,
                dwFlags: flags,
                time: 0,
                dwExtraInfo: 0,
            },
        },
    };

    let inputs = [
        make_input(modifier_vk, 0),
        make_input(key_vk, 0),
        make_input(key_vk, KEYEVENTF_KEYUP),
        make_input(modifier_vk, KEYEVENTF_KEYUP),
    ];

    unsafe {
        SendInput(
            inputs.len() as u32,
            inputs.as_ptr(),
            std::mem::size_of::<INPUT>() as i32,
        );
    }
}

/// Captures currently selected text on Windows using native Win32 `SendInput` (Ctrl+C).
pub fn capture_selected_text() -> String {
    let Ok(mut cb) = Clipboard::new() else {
        return String::new();
    };
    let old_clipboard = cb.get_text().unwrap_or_default();
    let _ = cb.set_text(String::new());

    // Ctrl+C ('C' = 0x43)
    send_key_combo(VK_CONTROL, 0x43);
    std::thread::sleep(Duration::from_millis(80));

    let captured = cb.get_text().unwrap_or_default();
    if captured.trim().is_empty() {
        let _ = cb.set_text(old_clipboard.clone());
        return old_clipboard.trim().to_string();
    }
    captured.trim().to_string()
}

/// Copies `text` to Windows clipboard and pastes into the previous window via native `SendInput`.
pub fn copy_and_paste(text: &str) -> PasteOutcome {
    if let Ok(mut cb) = Clipboard::new() {
        let _ = cb.set_text(text.to_string());
    }

    // Wait briefly for popup to hide and previous window to regain focus
    std::thread::sleep(Duration::from_millis(80));
    // Alt+Tab in case focus didn't auto-return, then Ctrl+V ('V' = 0x56)
    send_key_combo(VK_MENU, VK_TAB);
    std::thread::sleep(Duration::from_millis(80));
    send_key_combo(VK_CONTROL, 0x56);

    PasteOutcome::AutoPasted
}

/// Returns cursor-relative `(x, y)` clamped to the active monitor's work area.
pub fn cursor_popup_position(width: f32, height: f32) -> Option<(f32, f32)> {
    unsafe {
        let mut pt = POINT { x: 0, y: 0 };
        if GetCursorPos(&mut pt) == 0 {
            return None;
        }
        let hmon = MonitorFromPoint(pt, MONITOR_DEFAULTTONEAREST);
        let mut info: MONITORINFO = std::mem::zeroed();
        info.cbSize = std::mem::size_of::<MONITORINFO>() as u32;
        if GetMonitorInfoW(hmon, &mut info) == 0 {
            return None;
        }
        let r = info.rcWork;
        Some(clamp_popup_position(
            pt.x as f32,
            pt.y as f32,
            width,
            height,
            r.left as f32,
            r.top as f32,
            (r.right - r.left) as f32,
            (r.bottom - r.top) as f32,
        ))
    }
}

pub fn apply_auto_launch(enabled: bool) {
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let path = r"Software\Microsoft\Windows\CurrentVersion\Run";
    let Ok((key, _)) = hkcu.create_subkey(path) else {
        return;
    };
    if enabled {
        if let Ok(exe) = std::env::current_exe() {
            let value = format!("\"{}\"", exe.display());
            let _ = key.set_value("FixYourGrammar", &value);
        }
    } else {
        let _ = key.delete_value("FixYourGrammar");
    }
}

pub fn start_tray(tx: UnboundedSender<PlatformEvent>) {
    std::thread::Builder::new()
        .name("windows-tray".into())
        .spawn(move || {
            let Ok(img) = image::load_from_memory(APP_ICON_PNG) else {
                return;
            };
            let rgba = img
                .resize_exact(32, 32, image::imageops::FilterType::Lanczos3)
                .to_rgba8();
            let Ok(icon) = Icon::from_rgba(rgba.into_raw(), 32, 32) else {
                return;
            };

            let toggle_item = MenuItem::new("Toggle Popup", true, None);
            let settings_item = MenuItem::new("Open Settings", true, None);
            let quit_item = MenuItem::new("Quit", true, None);

            let menu = Menu::new();
            let _ = menu.append(&toggle_item);
            let _ = menu.append(&settings_item);
            let _ = menu.append(&PredefinedMenuItem::separator());
            let _ = menu.append(&quit_item);

            let _tray = TrayIconBuilder::new()
                .with_tooltip("Fix Your Grammar")
                .with_icon(icon)
                .with_menu(Box::new(menu))
                .build();

            let toggle_id = toggle_item.id().clone();
            let settings_id = settings_item.id().clone();
            let quit_id = quit_item.id().clone();

            let menu_rx = MenuEvent::receiver();
            let tray_rx = TrayIconEvent::receiver();

            loop {
                while let Ok(ev) = menu_rx.try_recv() {
                    if ev.id == toggle_id {
                        let _ = tx.send(PlatformEvent::TogglePopup);
                    } else if ev.id == settings_id {
                        let _ = tx.send(PlatformEvent::OpenSettings);
                    } else if ev.id == quit_id {
                        let _ = tx.send(PlatformEvent::Quit);
                    }
                }
                while let Ok(ev) = tray_rx.try_recv() {
                    if let TrayIconEvent::Click {
                        button: MouseButton::Left,
                        ..
                    } = ev
                    {
                        let _ = tx.send(PlatformEvent::OpenSettings);
                    }
                }
                std::thread::sleep(Duration::from_millis(50));
            }
        })
        .ok();
}

fn ipc_port_file() -> PathBuf {
    directories::ProjectDirs::from("com", "rafi3", "fix-your-grammar")
        .map(|d| d.config_dir().join("ipc.port"))
        .unwrap_or_else(|| PathBuf::from("ipc.port"))
}

pub async fn try_notify_existing_instance(command: &str) -> bool {
    let port_file = ipc_port_file();
    let Ok(port_str) = std::fs::read_to_string(&port_file) else {
        return false;
    };
    let Ok(port) = port_str.trim().parse::<u16>() else {
        return false;
    };
    if let Ok(mut stream) = TcpStream::connect(("127.0.0.1", port)).await {
        let _ = stream.write_all(command.as_bytes()).await;
        let _ = stream.shutdown().await;
        return true;
    }
    false
}

pub fn spawn_ipc_and_signal_listener(tx: UnboundedSender<PlatformEvent>) {
    tokio::spawn(async move {
        let Ok(listener) = TcpListener::bind(("127.0.0.1", 0)).await else {
            return;
        };
        if let Ok(addr) = listener.local_addr() {
            let port_file = ipc_port_file();
            if let Some(parent) = port_file.parent() {
                let _ = std::fs::create_dir_all(parent);
            }
            let _ = std::fs::write(&port_file, addr.port().to_string());
        }

        loop {
            let Ok((mut stream, _)) = listener.accept().await else {
                continue;
            };
            let mut buf = [0u8; 64];
            if let Ok(n) = stream.read(&mut buf).await {
                let cmd = String::from_utf8_lossy(&buf[..n]);
                match cmd.trim() {
                    "settings" => {
                        let _ = tx.send(PlatformEvent::OpenSettings);
                    }
                    "quit" => {
                        let _ = tx.send(PlatformEvent::Quit);
                    }
                    "noop" => {}
                    _ => {
                        let _ = tx.send(PlatformEvent::TogglePopup);
                    }
                }
            }
        }
    });
}
