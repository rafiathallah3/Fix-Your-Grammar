# Fix Your Grammar

Lightweight native AI-powered grammar correction tool for **Windows** and **Linux (EndeavourOS / Arch — Wayland & X11)**, written in Rust with `iced`.

![App Demo](front.gif)

## Features

- **Ultra-lightweight native binary** (~10 MB on disk, ~15–25 MB RAM vs ~200 MB+ in Electron) using `iced` daemon mode + `tiny-skia` software rendering (0 open windows when hidden).
- **Multi-provider with per-provider model selection**:
  - **Google Gemini**: preset picker (`gemini-2.5-flash`, `gemini-2.5-pro`, `gemini-2.5-flash-lite`, `gemini-2.0-flash`) or any custom Gemini model ID.
  - **OpenRouter**: preset picker (`google/gemini-2.5-flash`, `google/gemini-2.5-pro`, `anthropic/claude-3.5-sonnet`, `openai/gpt-4o-mini`, `meta-llama/llama-3.3-70b-instruct`) or any custom OpenRouter model slug.
- **Native OS integration**:
  - **Windows**: Native Win32 `SendInput` (instant capture & paste, zero PowerShell), global hotkey, cursor-relative positioning, system tray, and Registry autostart.
  - **Linux (Wayland & X11)**: Native `wl-clipboard-rs` + `arboard` selection capture, `ksni` D-Bus StatusNotifierItem tray, single-instance Unix socket (`--toggle`, `--settings`, `--quit`), `SIGUSR1`/`SIGUSR2` support, X11 global hotkey, and `wtype`/`ydotool`/`xdotool` auto-paste with copy-only fallback.

## Build & Run

```bash
cargo build --release
./target/release/fix-your-grammar
```

### EndeavourOS / Arch Linux Package

```bash
cd packaging/arch
makepkg -si
```

### Wayland Global Hotkey Setup (Hyprland / Sway / KDE Plasma)

Wayland compositors manage global shortcuts directly. Bind your preferred shortcut (e.g. `Alt+A`) to:

```bash
fix-your-grammar --toggle
```

(Or send `pkill -USR1 fix-your-grammar`.)

## How to Use

1. Open **Settings** from the system tray (or run `fix-your-grammar --settings`) and configure your **Provider**, **API Key**, and **Model**.
2. Highlight text anywhere and press your hotkey (`Alt+A` by default, or your Wayland compositor shortcut).
3. Click a suggestion once to preview it; click it a second time to copy & auto-paste it back. Press `Esc` to dismiss.

## Testing

```bash
cargo test
```
