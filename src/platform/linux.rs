use crate::platform::{PasteOutcome, PlatformEvent, APP_ICON_PNG};
use arboard::{Clipboard, GetExtLinux, LinuxClipboardKind, SetExtLinux};
use ksni::TrayService;
use std::io::Read;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{UnixListener, UnixStream};
use tokio::sync::mpsc::UnboundedSender;

pub fn is_wayland() -> bool {
    std::env::var_os("WAYLAND_DISPLAY").is_some()
        || std::env::var("XDG_SESSION_TYPE")
            .map(|v| v.eq_ignore_ascii_case("wayland"))
            .unwrap_or(false)
}

fn augmented_path() -> String {
    let home = std::env::var("HOME").unwrap_or_default();
    let local_bin = format!("{home}/.local/bin");
    let current = std::env::var("PATH").unwrap_or_default();
    if current.split(':').any(|p| p == local_bin) {
        current
    } else {
        format!("{local_bin}:/usr/local/bin:/usr/bin:/bin:{current}")
    }
}

fn read_wayland_clipboard(clipboard_type: wl_clipboard_rs::paste::ClipboardType) -> Option<String> {
    use wl_clipboard_rs::paste::{get_contents, MimeType, Seat};
    let (mut pipe, _mime) = get_contents(clipboard_type, Seat::Unspecified, MimeType::Text).ok()?;
    let mut contents = String::new();
    pipe.read_to_string(&mut contents).ok()?;
    let trimmed = contents.trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_string())
    }
}

fn read_arboard_selection(kind: LinuxClipboardKind) -> Option<String> {
    let mut cb = Clipboard::new().ok()?;
    let text = cb.get().clipboard(kind).text().ok()?;
    let trimmed = text.trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_string())
    }
}

/// Captures currently selected text on Linux (Wayland & X11):
/// 1. Native Wayland primary selection (`wl-clipboard-rs`, zero subprocess)
/// 2. X11 primary selection (`arboard`)
/// 3. Native Wayland regular clipboard
/// 4. X11 regular clipboard
/// 5. Fallback: synthesize Ctrl+C via `wtype` / `ydotool` / `xdotool` and re-read
pub fn capture_selected_text() -> String {
    if is_wayland() {
        if let Some(text) = read_wayland_clipboard(wl_clipboard_rs::paste::ClipboardType::Primary) {
            return text;
        }
    }

    if let Some(text) = read_arboard_selection(LinuxClipboardKind::Primary) {
        return text;
    }

    if is_wayland() {
        if let Some(text) = read_wayland_clipboard(wl_clipboard_rs::paste::ClipboardType::Regular) {
            return text;
        }
    }

    if let Some(text) = read_arboard_selection(LinuxClipboardKind::Clipboard) {
        return text;
    }

    // Fallback: trigger Ctrl+C if all selection/clipboard sources were empty
    let path_env = augmented_path();
    let triggered = try_run_cmd("wtype", &["-M", "ctrl", "c", "-m", "ctrl"], &path_env)
        || try_run_cmd("ydotool", &["key", "29:1", "46:1", "46:0", "29:0"], &path_env)
        || try_run_cmd("xdotool", &["key", "ctrl+c"], &path_env);

    if triggered {
        std::thread::sleep(Duration::from_millis(100));
        if is_wayland() {
            if let Some(text) =
                read_wayland_clipboard(wl_clipboard_rs::paste::ClipboardType::Regular)
            {
                return text;
            }
        }
        if let Some(text) = read_arboard_selection(LinuxClipboardKind::Clipboard) {
            return text;
        }
    }

    String::new()
}

/// Copies `text` to both Wayland and X11 clipboards + primary selection, then attempts auto-paste.
pub fn copy_and_paste(text: &str) -> PasteOutcome {
    // 1. Write via wl-clipboard-rs on Wayland (non-blocking background copy)
    if is_wayland() {
        use wl_clipboard_rs::copy::{MimeType, Options, Source};
        for cb_type in [
            wl_clipboard_rs::copy::ClipboardType::Regular,
            wl_clipboard_rs::copy::ClipboardType::Primary,
        ] {
            let mut opts = Options::new();
            opts.clipboard(cb_type);
            let _ = opts.copy(
                Source::Bytes(text.as_bytes().to_vec().into_boxed_slice()),
                MimeType::Text,
            );
        }
    }

    // 2. Also write via arboard (covers X11 and XWayland apps)
    if let Ok(mut cb) = Clipboard::new() {
        let _ = cb
            .set()
            .clipboard(LinuxClipboardKind::Clipboard)
            .text(text.to_string());
        let _ = cb
            .set()
            .clipboard(LinuxClipboardKind::Primary)
            .text(text.to_string());
    }

    // Wait briefly for the popup window to close and focus to return to the target app
    std::thread::sleep(Duration::from_millis(100));

    let path_env = augmented_path();
    if is_wayland() {
        if try_run_cmd("wtype", &["-M", "ctrl", "v", "-m", "ctrl"], &path_env)
            || try_run_cmd("ydotool", &["key", "29:1", "47:1", "47:0", "29:0"], &path_env)
        {
            return PasteOutcome::AutoPasted;
        }
        PasteOutcome::CopiedOnly
    } else if try_run_cmd("xdotool", &["key", "ctrl+v"], &path_env) {
        PasteOutcome::AutoPasted
    } else {
        PasteOutcome::CopiedOnly
    }
}

fn try_run_cmd(bin: &str, args: &[&str], path_env: &str) -> bool {
    Command::new(bin)
        .args(args)
        .env("PATH", path_env)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

/// On Wayland, compositors control floating window placement; return `None` to let the compositor center/place it.
pub fn cursor_popup_position(_width: f32, _height: f32) -> Option<(f32, f32)> {
    None
}

pub fn apply_auto_launch(enabled: bool) {
    let Some(home) = std::env::var_os("HOME") else {
        return;
    };
    let autostart_dir = PathBuf::from(home).join(".config").join("autostart");
    let autostart_file = autostart_dir.join("fix-your-grammar.desktop");

    if enabled {
        let _ = std::fs::create_dir_all(&autostart_dir);
        let exec_path = std::env::current_exe()
            .map(|p| p.display().to_string())
            .unwrap_or_else(|_| "fix-your-grammar".to_string());
        let content = format!(
            "[Desktop Entry]\n\
Type=Application\n\
Version=1.0\n\
Name=Fix Your Grammar\n\
GenericName=Grammar Tool\n\
Comment=Lightweight AI-powered grammar correction tool\n\
Icon=fix-your-grammar\n\
Exec={exec_path} --background\n\
Terminal=false\n\
Categories=Utility;TextTools;\n\
StartupNotify=false\n\
X-KDE-autostart-after=panel\n\
X-GNOME-Autostart-enabled=true\n"
        );
        if let Err(e) = std::fs::write(&autostart_file, content) {
            tracing::warn!(error = %e, "Failed to write Linux autostart desktop file");
        }
    } else if autostart_file.exists() {
        let _ = std::fs::remove_file(&autostart_file);
    }
}

struct AppTray {
    tx: UnboundedSender<PlatformEvent>,
    icon_pixmap: Vec<ksni::Icon>,
}

impl ksni::Tray for AppTray {
    fn id(&self) -> String {
        "fix-your-grammar".into()
    }

    fn title(&self) -> String {
        "Fix Your Grammar".into()
    }

    fn icon_name(&self) -> String {
        "fix-your-grammar".into()
    }

    fn icon_pixmap(&self) -> Vec<ksni::Icon> {
        self.icon_pixmap.clone()
    }

    fn tool_tip(&self) -> ksni::ToolTip {
        ksni::ToolTip {
            icon_name: "fix-your-grammar".into(),
            icon_pixmap: Vec::new(),
            title: "Fix Your Grammar".into(),
            description: "Click to open Settings".into(),
        }
    }

    fn activate(&mut self, _x: i32, _y: i32) {
        let _ = self.tx.send(PlatformEvent::OpenSettings);
    }

    fn menu(&self) -> Vec<ksni::MenuItem<Self>> {
        use ksni::menu::*;
        vec![
            StandardItem {
                label: "Toggle Popup".into(),
                activate: Box::new(|this: &mut Self| {
                    let _ = this.tx.send(PlatformEvent::TogglePopup);
                }),
                ..Default::default()
            }
            .into(),
            StandardItem {
                label: "Open Settings".into(),
                activate: Box::new(|this: &mut Self| {
                    let _ = this.tx.send(PlatformEvent::OpenSettings);
                }),
                ..Default::default()
            }
            .into(),
            MenuItem::Separator,
            StandardItem {
                label: "Quit".into(),
                activate: Box::new(|this: &mut Self| {
                    let _ = this.tx.send(PlatformEvent::Quit);
                }),
                ..Default::default()
            }
            .into(),
        ]
    }
}

fn load_tray_pixmap() -> Vec<ksni::Icon> {
    let Ok(img) = image::load_from_memory(APP_ICON_PNG) else {
        return Vec::new();
    };
    let resized = img
        .resize_exact(32, 32, image::imageops::FilterType::Lanczos3)
        .to_rgba8();
    // StatusNotifierItem expects ARGB32 in network byte order (big-endian: A, R, G, B)
    let mut argb = Vec::with_capacity(32 * 32 * 4);
    for px in resized.pixels() {
        argb.push(px[3]);
        argb.push(px[0]);
        argb.push(px[1]);
        argb.push(px[2]);
    }
    vec![ksni::Icon {
        width: 32,
        height: 32,
        data: argb,
    }]
}

pub fn start_tray(tx: UnboundedSender<PlatformEvent>) {
    let tray = AppTray {
        tx,
        icon_pixmap: load_tray_pixmap(),
    };
    let service = TrayService::new(tray);
    service.spawn();
}

pub fn ipc_socket_path() -> PathBuf {
    if let Some(runtime_dir) = std::env::var_os("XDG_RUNTIME_DIR") {
        PathBuf::from(runtime_dir).join("fix-your-grammar.sock")
    } else {
        let uid = unsafe { libc::geteuid() };
        PathBuf::from(format!("/tmp/fix-your-grammar-{uid}.sock"))
    }
}

/// Attempts to notify an already-running daemon over Unix domain socket.
/// Returns `true` if a running instance handled the command (caller should exit).
pub async fn try_notify_existing_instance(command: &str) -> bool {
    let sock_path = ipc_socket_path();
    if let Ok(mut stream) = UnixStream::connect(&sock_path).await {
        let _ = stream.write_all(command.as_bytes()).await;
        let _ = stream.shutdown().await;
        return true;
    }
    // Stale socket file if connect failed
    if sock_path.exists() {
        let _ = std::fs::remove_file(&sock_path);
    }
    false
}

/// Spawns the single-instance Unix socket listener + SIGUSR1/SIGUSR2 handlers.
pub fn spawn_ipc_and_signal_listener(tx: UnboundedSender<PlatformEvent>) {
    let sock_path = ipc_socket_path();
    let tx_ipc = tx.clone();

    tokio::spawn(async move {
        if sock_path.exists() {
            let _ = std::fs::remove_file(&sock_path);
        }
        let Ok(listener) = UnixListener::bind(&sock_path) else {
            tracing::warn!(path = %sock_path.display(), "Failed to bind single-instance socket");
            return;
        };

        loop {
            let Ok((mut stream, _)) = listener.accept().await else {
                continue;
            };
            let mut buf = [0u8; 64];
            if let Ok(n) = stream.read(&mut buf).await {
                let cmd = String::from_utf8_lossy(&buf[..n]);
                match cmd.trim() {
                    "settings" => {
                        let _ = tx_ipc.send(PlatformEvent::OpenSettings);
                    }
                    "quit" => {
                        let _ = tx_ipc.send(PlatformEvent::Quit);
                    }
                    "noop" => {}
                    _ => {
                        let _ = tx_ipc.send(PlatformEvent::TogglePopup);
                    }
                }
            }
        }
    });

    // SIGUSR1 & SIGUSR2 toggle popup (Wayland compositor compatibility)
    let tx_sig1 = tx.clone();
    tokio::spawn(async move {
        use tokio::signal::unix::{signal, SignalKind};
        if let Ok(mut sig1) = signal(SignalKind::user_defined1()) {
            while sig1.recv().await.is_some() {
                let _ = tx_sig1.send(PlatformEvent::TogglePopup);
            }
        }
    });

    let tx_sig2 = tx;
    tokio::spawn(async move {
        use tokio::signal::unix::{signal, SignalKind};
        if let Ok(mut sig2) = signal(SignalKind::user_defined2()) {
            while sig2.recv().await.is_some() {
                let _ = tx_sig2.send(PlatformEvent::TogglePopup);
            }
        }
    });
}
