#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod config;
mod llm;
mod platform;
mod state;
mod ui;

use crate::config::Settings;
use crate::platform::PlatformEvent;
use crate::ui::{AppInit, GrammarApp};
use tokio::sync::mpsc;

fn parse_cli_command(args: &[String]) -> &'static str {
    if args.iter().any(|a| a == "--settings") {
        "settings"
    } else if args.iter().any(|a| a == "--quit") {
        "quit"
    } else if args.iter().any(|a| a == "--background") {
        "noop"
    } else {
        "toggle"
    }
}

fn main() -> iced::Result {
    let _ = dotenvy::dotenv();

    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("fix_your_grammar=info,warn")),
        )
        .init();

    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|a| a == "--version" || a == "-V") {
        println!("fix-your-grammar {}", env!("CARGO_PKG_VERSION"));
        return Ok(());
    }
    if args.iter().any(|a| a == "--help" || a == "-h") {
        println!(
            "Fix Your Grammar v{}\n\n\
             USAGE:\n\
               fix-your-grammar [OPTIONS]\n\n\
             OPTIONS:\n\
               --background  Start silently in the system tray (no-op if already running)\n\
               --toggle      Toggle the floating grammar popup (or notify running daemon)\n\
               --settings    Open the Settings window (or notify running daemon)\n\
               --quit        Quit the running daemon\n\
               -V, --version Print version\n\
               -h, --help    Print help",
            env!("CARGO_PKG_VERSION")
        );
        return Ok(());
    }

    let cli_cmd = parse_cli_command(&args);

    // Check if an instance is already running before booting iced
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("failed to build bootstrap tokio runtime");

    let notified_existing = rt.block_on(platform::try_notify_existing_instance(cli_cmd));
    drop(rt);

    if notified_existing {
        tracing::info!(command = cli_cmd, "Notified running daemon; exiting");
        return Ok(());
    }

    if cli_cmd == "quit" {
        tracing::info!("No running daemon found to quit");
        return Ok(());
    }

    let (settings, settings_path) = Settings::load_default();
    platform::apply_auto_launch(settings.auto_launch);

    let (event_tx, event_rx) = mpsc::unbounded_channel::<PlatformEvent>();

    // Start system tray and global hotkey listener
    platform::start_tray(event_tx.clone());
    let hotkey_handle = platform::hotkey::start_hotkey_listener(&settings.keybind, event_tx.clone());

    let is_background = args.iter().any(|a| a == "--background");
    let open_settings_on_start = args.iter().any(|a| a == "--settings");
    let open_popup_on_start = args.iter().any(|a| a == "--toggle")
        || (!is_background && !open_settings_on_start);

    // Start single-instance IPC + Linux SIGUSR1/SIGUSR2 listener inside a background tokio runtime
    std::thread::Builder::new()
        .name("ipc-runtime".into())
        .spawn(move || {
            let rt = tokio::runtime::Builder::new_multi_thread()
                .worker_threads(1)
                .enable_all()
                .build()
                .expect("failed to build IPC runtime");
            rt.block_on(async move {
                platform::spawn_ipc_and_signal_listener(event_tx);
                std::future::pending::<()>().await;
            });
        })
        .expect("failed to spawn IPC thread");

    let init = AppInit {
        settings,
        settings_path,
        platform_rx: event_rx,
        hotkey_handle,
        open_popup_on_start,
        open_settings_on_start,
    };

    let init_cell = std::cell::RefCell::new(Some(init));

    iced::daemon(GrammarApp::title, GrammarApp::update, GrammarApp::view)
        .default_font(ui::theme::FONT_UI)
        .subscription(GrammarApp::subscription)
        .theme(GrammarApp::theme)
        .style(GrammarApp::style)
        .run_with(move || {
            let init = init_cell
                .borrow_mut()
                .take()
                .expect("AppInit should only be consumed once");
            GrammarApp::new(init)
        })
}
