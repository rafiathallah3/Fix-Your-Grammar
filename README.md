<div align="center">
  <a href="https://github.com/rafiathallah3/Fix-Your-Grammar/releases" title="Fix Your Grammar v2.0.0: download the latest Windows or Linux release">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="assets/banner-dark.png" />
      <source media="(prefers-color-scheme: light)" srcset="assets/banner-light.png" />
      <img alt="Fix Your Grammar banner showing the floating popup with Corrected and Improved suggestions" src="assets/banner-light.png" width="100%" />
    </picture>
  </a>

  <br /><br />

  <a href="https://github.com/rafiathallah3/Fix-Your-Grammar" title="Fix Your Grammar: native Rust and iced desktop daemon">
    <img src="assets/icon.png" alt="Fix Your Grammar logo" width="64" height="64" />
  </a>

  <h1>Fix Your Grammar</h1>

  <p>
    Native AI grammar correction tool for Windows and Linux (Wayland &amp; X11), rewritten in Rust with <code>iced</code>.
  </p>

  <p>
    <a href="https://github.com/rafiathallah3/Fix-Your-Grammar/releases" title="Latest release: v2.0.0 (~10 MB native binary)">
      <img src="https://img.shields.io/badge/version-2.0.0-4b83d1?style=flat-square" alt="Version 2.0.0" />
    </a>
    <a href="https://www.rust-lang.org/" title="Written in Rust 2021 edition with LTO and stripped release profile">
      <img src="https://img.shields.io/badge/Rust-2021-c43b73?style=flat-square&logo=rust&logoColor=white" alt="Rust" />
    </a>
    <a href="https://iced.rs/" title="Rendered with iced 0.13 daemon mode and tiny-skia">
      <img src="https://img.shields.io/badge/GUI-iced%200.13-2f5da8?style=flat-square" alt="iced 0.13" />
    </a>
    <a href="#install" title="Runs on Windows 10/11 and Linux (Arch / EndeavourOS, Wayland & X11)">
      <img src="https://img.shields.io/badge/platform-Windows%20%7C%20Linux-2b9688?style=flat-square" alt="Windows and Linux" />
    </a>
    <a href="Cargo.toml" title="Licensed under the MIT License">
      <img src="https://img.shields.io/badge/license-MIT-475685?style=flat-square" alt="MIT License" />
    </a>
  </p>
</div>

## Features

- Native Rust binary (~10 MB on disk, ~15–25 MB RAM compared to 200 MB+ in the old Electron version) running in `iced` daemon mode with `tiny-skia` software rendering and zero open windows when idle.
- Two side-by-side results in a 520x370 floating popup: `Corrected` fixes grammar, spelling, and punctuation while keeping your original phrasing; `Improved` rewrites for more natural wording.
- Two-click workflow: click once to preview the full suggestion in the top box, click again to copy and auto-paste it back into the app you came from, or press `Esc` to close.
- Caches the last `(text, provider, model)` result for instant reopens, retries transient API errors up to three times, and drops stale out-of-order responses.
- Windows integration via native Win32 `SendInput` (no PowerShell spawning), global hotkey, cursor-relative placement, system tray, and Registry autostart.
- Linux integration (Wayland and X11) via `wl-clipboard-rs` and `arboard`, `ksni` D-Bus StatusNotifierItem tray, single-instance Unix socket, `SIGUSR1`/`SIGUSR2` signals, X11 global hotkey, and `wtype`/`ydotool`/`xdotool` auto-paste with copy-only fallback.

## AI providers

Pick a provider in Settings or switch models on the fly. All three accept custom model IDs in addition to presets.

| Provider | Default model | Presets | Auth / config |
| --- | --- | --- | --- |
| **Google Gemini** | `gemini-2.5-flash` | `gemini-2.5-pro`, `gemini-2.5-flash-lite`, `gemini-2.0-flash` | API key in Settings or `GOOGLE_API_KEY` env var |
| **OpenRouter** | `google/gemini-2.5-flash` | `google/gemini-2.5-pro`, `anthropic/claude-3.5-sonnet`, `openai/gpt-4o-mini`, `meta-llama/llama-3.3-70b-instruct` | OpenRouter API key in Settings |
| **Ollama (Local)** | Auto-detected via `/api/tags` | `qwen3-vl:4b`, `qwen2.5-coder:7b`, `qwen3:4b`, `qwen2.5:7b` | No API key; uses `http://localhost:11434` or `OLLAMA_HOST` |

For local reasoning models in Ollama, the app sends `think: false` for faster responses, falls back automatically if the model rejects that flag, and strips `<think>` blocks from output.

## Themes

Settings includes four theme modes:

- `Rem Sky 2.0`: misty light blue with ribbon-rose secondary accents (default on Linux).
- `Glacial Sky Mist`: lighter ocean-blue variant.
- `Dark Slate`: dark surface with sky-blue and pink accents (default on Windows).
- `Auto (Hyprland)`: reads `~/.config/hypr/current_theme.txt` to stay in sync with your Hyprland setup.

## Install

Download prebuilt x86_64 binaries for Windows (`fix-your-grammar.exe`) and Linux (`fix-your-grammar`) from [GitHub Releases](https://github.com/rafiathallah3/Fix-Your-Grammar/releases).

<details open>
  <summary title="Build from source with Cargo"><strong>Build from source</strong></summary>

On Debian/Ubuntu, install the native windowing and D-Bus libraries first:

```bash
sudo apt-get install -y libxkbcommon-dev libwayland-dev libx11-dev libdbus-1-dev pkg-config
```

Then compile, run, or run the test suite:

```bash
cargo build --release
./target/release/fix-your-grammar
cargo test
```

</details>

<details>
  <summary title="Install via the bundled Arch / EndeavourOS PKGBUILD"><strong>Arch Linux / EndeavourOS package</strong></summary>

```bash
cd packaging/arch
makepkg -si
```

</details>

<details>
  <summary title="Configure global hotkeys on Hyprland, Sway, or KDE Plasma"><strong>Wayland global hotkey setup (Hyprland / Sway / KDE Plasma)</strong></summary>

Wayland compositors handle global shortcuts directly. Bind your preferred keybind (such as `Alt+A`) to:

```bash
fix-your-grammar --toggle
```

You can also signal the running daemon with `pkill -USR1 fix-your-grammar`.

</details>

## Usage

1. Open Settings from the system tray (or run `fix-your-grammar --settings`) and configure your provider, API key (not needed for Ollama), model, and theme.
2. Highlight text in any application and press `Alt+A` (or your Wayland compositor binding).
3. Click a suggestion once to preview the full text; click it a second time to copy and auto-paste it back. Press `Esc` to dismiss.

<details>
  <summary title="Show raw desktop capture of the native floating popup"><strong>Raw desktop capture</strong></summary>
  <br />
  <div align="center">
    <a href="front.gif" title="Raw desktop capture of Fix Your Grammar in action">
      <img src="front.gif" alt="Raw desktop recording of Fix Your Grammar" width="800" />
    </a>
  </div>
</details>

## CLI flags

| Flag | Behavior |
| --- | --- |
| `--background` | Start silently in the system tray (no-op if already running) |
| `--toggle` | Toggle the floating popup or notify the running daemon |
| `--settings` | Open the Settings window or notify the running daemon |
| `--quit` | Quit the running daemon |
| `-V`, `--version` | Print the package version |
| `-h`, `--help` | Print CLI usage |

## License

MIT. See [Cargo.toml](Cargo.toml).
