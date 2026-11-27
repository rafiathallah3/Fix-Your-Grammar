use crate::platform::PlatformEvent;
use global_hotkey::hotkey::{Code, HotKey, Modifiers};
use global_hotkey::{GlobalHotKeyEvent, GlobalHotKeyManager, HotKeyState};
use std::sync::mpsc;
use tokio::sync::mpsc::UnboundedSender;

pub enum HotkeyCommand {
    Update(String),
    Shutdown,
}

#[derive(Clone)]
pub struct HotkeyHandle {
    tx: Option<mpsc::Sender<HotkeyCommand>>,
}

impl HotkeyHandle {
    pub fn disabled() -> Self {
        Self { tx: None }
    }

    pub fn update(&self, keybind: &str) {
        if let Some(tx) = &self.tx {
            let _ = tx.send(HotkeyCommand::Update(keybind.to_string()));
        }
    }

    pub fn shutdown(&self) {
        if let Some(tx) = &self.tx {
            let _ = tx.send(HotkeyCommand::Shutdown);
        }
    }
}

/// Parses a human-readable keybind string like `"Alt+A"` or `"Ctrl+Shift+G"` into a `HotKey`.
pub fn parse_keybind(input: &str) -> Result<HotKey, String> {
    let mut modifiers = Modifiers::empty();
    let mut key_code: Option<Code> = None;

    for raw_part in input.split('+') {
        let part = raw_part.trim();
        if part.is_empty() {
            continue;
        }
        match part.to_ascii_lowercase().as_str() {
            "ctrl" | "control" | "commandorcontrol" => modifiers |= Modifiers::CONTROL,
            "alt" | "option" => modifiers |= Modifiers::ALT,
            "shift" => modifiers |= Modifiers::SHIFT,
            "super" | "meta" | "win" | "cmd" | "command" => modifiers |= Modifiers::SUPER,
            other => {
                if key_code.is_some() {
                    return Err(format!("Multiple non-modifier keys in keybind: {input}"));
                }
                key_code = Some(parse_key_code(other)?);
            }
        }
    }

    let code = key_code.ok_or_else(|| format!("No key specified in keybind: {input}"))?;
    let mods = if modifiers.is_empty() {
        None
    } else {
        Some(modifiers)
    };
    Ok(HotKey::new(mods, code))
}

fn parse_key_code(k: &str) -> Result<Code, String> {
    let code = match k {
        "a" => Code::KeyA,
        "b" => Code::KeyB,
        "c" => Code::KeyC,
        "d" => Code::KeyD,
        "e" => Code::KeyE,
        "f" => Code::KeyF,
        "g" => Code::KeyG,
        "h" => Code::KeyH,
        "i" => Code::KeyI,
        "j" => Code::KeyJ,
        "k" => Code::KeyK,
        "l" => Code::KeyL,
        "m" => Code::KeyM,
        "n" => Code::KeyN,
        "o" => Code::KeyO,
        "p" => Code::KeyP,
        "q" => Code::KeyQ,
        "r" => Code::KeyR,
        "s" => Code::KeyS,
        "t" => Code::KeyT,
        "u" => Code::KeyU,
        "v" => Code::KeyV,
        "w" => Code::KeyW,
        "x" => Code::KeyX,
        "y" => Code::KeyY,
        "z" => Code::KeyZ,
        "0" => Code::Digit0,
        "1" => Code::Digit1,
        "2" => Code::Digit2,
        "3" => Code::Digit3,
        "4" => Code::Digit4,
        "5" => Code::Digit5,
        "6" => Code::Digit6,
        "7" => Code::Digit7,
        "8" => Code::Digit8,
        "9" => Code::Digit9,
        "space" => Code::Space,
        "enter" | "return" => Code::Enter,
        "tab" => Code::Tab,
        "backspace" => Code::Backspace,
        "delete" => Code::Delete,
        "escape" | "esc" => Code::Escape,
        "home" => Code::Home,
        "end" => Code::End,
        "pageup" => Code::PageUp,
        "pagedown" => Code::PageDown,
        "insert" => Code::Insert,
        "arrowup" | "up" => Code::ArrowUp,
        "arrowdown" | "down" => Code::ArrowDown,
        "arrowleft" | "left" => Code::ArrowLeft,
        "arrowright" | "right" => Code::ArrowRight,
        "f1" => Code::F1,
        "f2" => Code::F2,
        "f3" => Code::F3,
        "f4" => Code::F4,
        "f5" => Code::F5,
        "f6" => Code::F6,
        "f7" => Code::F7,
        "f8" => Code::F8,
        "f9" => Code::F9,
        "f10" => Code::F10,
        "f11" => Code::F11,
        "f12" => Code::F12,
        _ => return Err(format!("Unsupported key: {k}")),
    };
    Ok(code)
}

/// Starts the global hotkey manager thread (active on Windows and Linux X11).
/// On Wayland sessions, returns a no-op handle because Wayland compositors own global shortcuts
/// (users bind their compositor shortcut to `fix-your-grammar --toggle` or `SIGUSR1`).
pub fn start_hotkey_listener(
    initial_keybind: &str,
    event_tx: UnboundedSender<PlatformEvent>,
) -> HotkeyHandle {
    #[cfg(target_os = "linux")]
    if crate::platform::is_wayland() {
        tracing::info!(
            "Wayland session detected; global shortcut grab skipped. Bind your compositor hotkey to `fix-your-grammar --toggle` or `pkill -USR1 fix-your-grammar`."
        );
        return HotkeyHandle::disabled();
    }

    let (cmd_tx, cmd_rx) = mpsc::channel::<HotkeyCommand>();
    let initial = initial_keybind.to_string();

    std::thread::Builder::new()
        .name("hotkey-listener".into())
        .spawn(move || {
            let manager = match GlobalHotKeyManager::new() {
                Ok(m) => m,
                Err(e) => {
                    tracing::warn!(error = %e, "Failed to initialize GlobalHotKeyManager");
                    return;
                }
            };

            let mut current_hotkey: Option<HotKey> = None;

            let register_new = |mgr: &GlobalHotKeyManager,
                                current: &mut Option<HotKey>,
                                spec: &str| {
                if let Some(old) = current.take() {
                    let _ = mgr.unregister(old);
                }
                match parse_keybind(spec) {
                    Ok(hk) => match mgr.register(hk) {
                        Ok(()) => {
                            tracing::info!(keybind = spec, "Registered global hotkey");
                            *current = Some(hk);
                        }
                        Err(e) => {
                            tracing::warn!(keybind = spec, error = %e, "Failed to register global hotkey");
                        }
                    },
                    Err(e) => {
                        tracing::warn!(keybind = spec, error = %e, "Invalid keybind string");
                    }
                }
            };

            register_new(&manager, &mut current_hotkey, &initial);

            let receiver = GlobalHotKeyEvent::receiver();

            loop {
                // Check hotkey events without busy-spinning
                while let Ok(ev) = receiver.try_recv() {
                    if ev.state == HotKeyState::Pressed {
                        if let Some(hk) = current_hotkey {
                            if ev.id == hk.id() {
                                let _ = event_tx.send(PlatformEvent::TogglePopup);
                            }
                        }
                    }
                }

                match cmd_rx.recv_timeout(std::time::Duration::from_millis(50)) {
                    Ok(HotkeyCommand::Update(new_spec)) => {
                        register_new(&manager, &mut current_hotkey, &new_spec);
                    }
                    Ok(HotkeyCommand::Shutdown) | Err(mpsc::RecvTimeoutError::Disconnected) => {
                        if let Some(old) = current_hotkey.take() {
                            let _ = manager.unregister(old);
                        }
                        break;
                    }
                    Err(mpsc::RecvTimeoutError::Timeout) => {}
                }
            }
        })
        .ok();

    HotkeyHandle { tx: Some(cmd_tx) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_standard_keybinds() {
        let hk = parse_keybind("Alt+A").unwrap();
        assert_eq!(hk, HotKey::new(Some(Modifiers::ALT), Code::KeyA));

        let hk2 = parse_keybind("Ctrl+Shift+G").unwrap();
        assert_eq!(
            hk2,
            HotKey::new(Some(Modifiers::CONTROL | Modifiers::SHIFT), Code::KeyG)
        );

        let hk3 = parse_keybind("Super+Space").unwrap();
        assert_eq!(hk3, HotKey::new(Some(Modifiers::SUPER), Code::Space));

        let hk4 = parse_keybind("F9").unwrap();
        assert_eq!(hk4, HotKey::new(None, Code::F9));
    }

    #[test]
    fn rejects_invalid_keybinds() {
        assert!(parse_keybind("").is_err());
        assert!(parse_keybind("Ctrl+Alt").is_err());
        assert!(parse_keybind("Alt+UnknownKey").is_err());
    }
}
