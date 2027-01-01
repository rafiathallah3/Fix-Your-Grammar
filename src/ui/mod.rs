pub mod popup;
pub mod settings;
pub mod theme;

use crate::config::{Provider, Settings, ThemePreference, DEFAULT_KEYBIND};
use crate::llm::{GrammarResult, LlmClient};
use crate::platform::{self, hotkey::HotkeyHandle, PasteOutcome, PlatformEvent, APP_ICON_PNG};
use crate::state::GrammarCoordinator;
use crate::ui::theme::{resolve_palette, AppPalette};
use iced::keyboard::{self, Key, Modifiers};
use iced::widget::container;
use iced::{window, Element, Point, Size, Subscription, Task, Theme};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::sync::mpsc::UnboundedReceiver;

pub const POPUP_WIDTH: f32 = 520.0;
pub const POPUP_HEIGHT: f32 = 370.0;
pub const SETTINGS_WIDTH: f32 = 440.0;
pub const SETTINGS_HEIGHT: f32 = 590.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SelectedCard {
    None,
    Corrected,
    Improved,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum OllamaDiscoveryState {
    #[default]
    Idle,
    Loading,
    Connected(usize),
    Offline,
}

#[derive(Debug, Clone)]
pub enum Message {
    Platform(PlatformEvent),
    WindowCloseRequested(window::Id),
    KeyPressed(Key, Modifiers),
    // Popup actions
    ClickCorrected,
    ClickImproved,
    GrammarCompleted {
        request_id: u64,
        result: Result<GrammarResult, String>,
    },
    PasteFinished(PasteOutcome),
    TickLoading,
    // Settings actions
    ThemeChanged(ThemePreference),
    ProviderChanged(Provider),
    GeminiKeyChanged(String),
    GeminiModelPresetSelected(String),
    GeminiModelChanged(String),
    OrKeyChanged(String),
    OrModelPresetSelected(String),
    OrModelChanged(String),
    OllamaUrlChanged(String),
    OllamaModelPresetSelected(String),
    OllamaModelChanged(String),
    RefreshOllamaModels,
    OllamaModelsLoaded {
        seq: u64,
        result: Result<Vec<String>, String>,
    },
    StartRecordingKeybind,
    ResetKeybind,
    AutoLaunchToggled(bool),
    SaveSettings,
    ClearSaveStatus,
    ResetMainWindow,
    ClearResetStatus,
}

pub struct AppInit {
    pub settings: Settings,
    pub settings_path: PathBuf,
    pub platform_rx: UnboundedReceiver<PlatformEvent>,
    pub hotkey_handle: HotkeyHandle,
    pub open_popup_on_start: bool,
    pub open_settings_on_start: bool,
}

pub struct GrammarApp {
    pub settings: Settings,
    pub settings_path: PathBuf,
    pub draft_settings: Settings,
    pub palette: AppPalette,
    pub recording_keybind: bool,
    pub save_feedback: Option<&'static str>,
    pub reset_feedback: Option<&'static str>,
    pub ollama_models: Vec<String>,
    pub ollama_status: OllamaDiscoveryState,
    ollama_fetch_seq: u64,

    pub popup_window: Option<window::Id>,
    pub settings_window: Option<window::Id>,

    pub coordinator: GrammarCoordinator,
    pub llm_client: LlmClient,
    pub hotkey_handle: HotkeyHandle,
    platform_rx: Arc<Mutex<Option<UnboundedReceiver<PlatformEvent>>>>,

    // Popup view state
    pub display_text: String,
    pub corrected_text: String,
    pub improved_text: String,
    pub is_loading: bool,
    pub loading_tick: usize,
    pub selected_card: SelectedCard,
    pub status_note: Option<String>,
}

impl GrammarApp {
    pub fn new(init: AppInit) -> (Self, Task<Message>) {
        let palette = resolve_palette(init.settings.theme);
        let mut app = Self {
            draft_settings: init.settings.clone(),
            palette,
            settings: init.settings,
            settings_path: init.settings_path,
            recording_keybind: false,
            save_feedback: None,
            reset_feedback: None,
            ollama_models: Vec::new(),
            ollama_status: OllamaDiscoveryState::Idle,
            ollama_fetch_seq: 0,
            popup_window: None,
            settings_window: None,
            coordinator: GrammarCoordinator::new(),
            llm_client: LlmClient::new(),
            hotkey_handle: init.hotkey_handle,
            platform_rx: Arc::new(Mutex::new(Some(init.platform_rx))),
            display_text: String::new(),
            corrected_text: String::new(),
            improved_text: String::new(),
            is_loading: false,
            loading_tick: 0,
            selected_card: SelectedCard::None,
            status_note: None,
        };

        let mut tasks = Vec::new();
        if init.open_popup_on_start {
            tasks.push(app.open_popup());
        }
        if init.open_settings_on_start {
            tasks.push(app.open_settings());
        }

        (app, Task::batch(tasks))
    }

    pub fn title(&self, id: window::Id) -> String {
        if Some(id) == self.settings_window {
            "Fix Your Grammar — Settings".to_string()
        } else {
            "Fix Your Grammar".to_string()
        }
    }

    pub fn theme(&self, _id: window::Id) -> Theme {
        self.palette.to_iced_theme()
    }

    pub fn style(&self, _theme: &Theme) -> iced::daemon::Appearance {
        iced::daemon::Appearance {
            background_color: self.palette.popup_bg,
            text_color: self.palette.text,
        }
    }

    pub fn subscription(&self) -> Subscription<Message> {
        let mut subs = vec![
            window::close_requests().map(Message::WindowCloseRequested),
            keyboard::on_key_press(|key, modifiers| Some(Message::KeyPressed(key, modifiers))),
            platform_event_subscription(Arc::clone(&self.platform_rx)),
        ];

        if self.is_loading && self.popup_window.is_some() {
            subs.push(
                iced::time::every(Duration::from_millis(120)).map(|_| Message::TickLoading),
            );
        }

        Subscription::batch(subs)
    }

    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Platform(ev) => match ev {
                PlatformEvent::TogglePopup => {
                    if self.popup_window.is_some() {
                        self.close_popup()
                    } else {
                        self.open_popup()
                    }
                }
                PlatformEvent::OpenSettings => self.open_settings(),
                PlatformEvent::Quit => {
                    self.hotkey_handle.shutdown();
                    iced::exit()
                }
            },

            Message::WindowCloseRequested(id) => {
                if Some(id) == self.popup_window {
                    self.close_popup()
                } else if Some(id) == self.settings_window {
                    self.settings_window = None;
                    self.recording_keybind = false;
                    window::close(id)
                } else {
                    window::close(id)
                }
            }

            Message::KeyPressed(key, modifiers) => {
                if self.recording_keybind && self.settings_window.is_some() {
                    if let Some(combo) = format_recorded_keybind(&key, modifiers) {
                        self.draft_settings.keybind = combo;
                        self.recording_keybind = false;
                    }
                    return Task::none();
                }

                if matches!(key, Key::Named(keyboard::key::Named::Escape))
                    && self.popup_window.is_some()
                {
                    return self.close_popup();
                }

                Task::none()
            }

            Message::ClickCorrected => self.handle_card_click(SelectedCard::Corrected),
            Message::ClickImproved => self.handle_card_click(SelectedCard::Improved),

            Message::GrammarCompleted { request_id, result } => {
                match result {
                    Ok(res) => {
                        if self.coordinator.apply_success(request_id, res.clone()) {
                            self.corrected_text = res.corrected;
                            self.improved_text = res.improved;
                            self.is_loading = false;
                        }
                    }
                    Err(err_msg) => {
                        if self.coordinator.apply_error(request_id) {
                            self.corrected_text.clear();
                            self.improved_text.clear();
                            self.is_loading = false;
                            self.display_text = format!("LLM Error: {err_msg}");
                        }
                    }
                }
                Task::none()
            }

            Message::PasteFinished(outcome) => {
                if outcome == PasteOutcome::CopiedOnly {
                    self.status_note = Some("Copied to clipboard (press Ctrl+V)".into());
                }
                Task::none()
            }

            Message::TickLoading => {
                self.loading_tick = self.loading_tick.wrapping_add(1);
                Task::none()
            }

            // Settings messages
            Message::ThemeChanged(pref) => {
                self.draft_settings.theme = pref;
                self.palette = resolve_palette(pref);
                Task::none()
            }
            Message::ProviderChanged(provider) => {
                self.draft_settings.provider = provider;
                if provider == Provider::Ollama {
                    self.fetch_ollama_models()
                } else {
                    Task::none()
                }
            }
            Message::GeminiKeyChanged(v) => {
                self.draft_settings.gemini_api_key = v;
                Task::none()
            }
            Message::GeminiModelPresetSelected(preset) => {
                if preset != settings::CUSTOM_MODEL_LABEL {
                    self.draft_settings.gemini_model = preset;
                }
                Task::none()
            }
            Message::GeminiModelChanged(v) => {
                self.draft_settings.gemini_model = v;
                Task::none()
            }
            Message::OrKeyChanged(v) => {
                self.draft_settings.or_api_key = v;
                Task::none()
            }
            Message::OrModelPresetSelected(preset) => {
                if preset != settings::CUSTOM_MODEL_LABEL {
                    self.draft_settings.or_model = preset;
                }
                Task::none()
            }
            Message::OrModelChanged(v) => {
                self.draft_settings.or_model = v;
                Task::none()
            }
            Message::OllamaUrlChanged(v) => {
                self.draft_settings.ollama_base_url = v;
                Task::none()
            }
            Message::OllamaModelPresetSelected(preset) => {
                if preset != settings::CUSTOM_MODEL_LABEL {
                    self.draft_settings.ollama_model = preset;
                }
                Task::none()
            }
            Message::OllamaModelChanged(v) => {
                self.draft_settings.ollama_model = v;
                Task::none()
            }
            Message::RefreshOllamaModels => self.fetch_ollama_models(),
            Message::OllamaModelsLoaded { seq, result } => {
                if seq != self.ollama_fetch_seq {
                    return Task::none();
                }
                match result {
                    Ok(models) => {
                        let count = models.len();
                        self.ollama_models = models;
                        self.ollama_status = OllamaDiscoveryState::Connected(count);
                    }
                    Err(err) => {
                        tracing::debug!(error = %err, "Failed to discover local Ollama models");
                        self.ollama_models.clear();
                        self.ollama_status = OllamaDiscoveryState::Offline;
                    }
                }
                Task::none()
            }
            Message::StartRecordingKeybind => {
                self.recording_keybind = true;
                Task::none()
            }
            Message::ResetKeybind => {
                self.recording_keybind = false;
                self.draft_settings.keybind = DEFAULT_KEYBIND.to_string();
                Task::none()
            }
            Message::AutoLaunchToggled(enabled) => {
                self.draft_settings.auto_launch = enabled;
                Task::none()
            }
            Message::SaveSettings => {
                let mut updated = self.draft_settings.clone();
                updated.normalize();

                let keybind_changed = updated.keybind != self.settings.keybind;
                let auto_launch_changed = updated.auto_launch != self.settings.auto_launch;

                if let Err(e) = updated.save_to(&self.settings_path) {
                    tracing::error!(error = %e, "Failed to save settings");
                    self.save_feedback = Some("Save failed!");
                } else {
                    self.settings = updated.clone();
                    self.draft_settings = updated;
                    self.palette = resolve_palette(self.settings.theme);
                    if keybind_changed {
                        self.hotkey_handle.update(&self.settings.keybind);
                    }
                    if auto_launch_changed {
                        platform::apply_auto_launch(self.settings.auto_launch);
                    }
                    self.save_feedback = Some("Saved!");
                }

                Task::perform(
                    async {
                        tokio::time::sleep(Duration::from_millis(1400)).await;
                    },
                    |_| Message::ClearSaveStatus,
                )
            }
            Message::ClearSaveStatus => {
                self.save_feedback = None;
                Task::none()
            }
            Message::ResetMainWindow => {
                self.coordinator.reset();
                self.reset_feedback = Some("Reset!");
                let close_task = self.close_popup();
                let clear_task = Task::perform(
                    async {
                        tokio::time::sleep(Duration::from_millis(1400)).await;
                    },
                    |_| Message::ClearResetStatus,
                );
                Task::batch([close_task, clear_task])
            }
            Message::ClearResetStatus => {
                self.reset_feedback = None;
                Task::none()
            }
        }
    }

    pub fn view(&self, id: window::Id) -> Element<'_, Message> {
        if Some(id) == self.settings_window {
            settings::view(self)
        } else if Some(id) == self.popup_window {
            popup::view(self)
        } else {
            container("").into()
        }
    }

    fn handle_card_click(&mut self, card: SelectedCard) -> Task<Message> {
        let text = match card {
            SelectedCard::Corrected => self.corrected_text.clone(),
            SelectedCard::Improved => self.improved_text.clone(),
            SelectedCard::None => return Task::none(),
        };
        if text.is_empty() {
            return Task::none();
        }

        if self.selected_card != card {
            // First click: preview full text & highlight border
            self.selected_card = card;
            self.display_text = text;
            Task::none()
        } else {
            // Second click: hide popup and copy + auto-paste
            let close_task = self.close_popup();
            let paste_task = Task::perform(
                async move {
                    tokio::task::spawn_blocking(move || platform::copy_and_paste(&text))
                        .await
                        .unwrap_or(PasteOutcome::CopiedOnly)
                },
                Message::PasteFinished,
            );
            Task::batch([close_task, paste_task])
        }
    }

    fn open_popup(&mut self) -> Task<Message> {
        // Re-sync with ~/.config/hypr/current_theme.txt whenever popup opens in Auto mode
        self.palette = resolve_palette(self.settings.theme);
        let captured = platform::capture_selected_text();
        self.selected_card = SelectedCard::None;
        self.status_note = None;

        let position = platform::cursor_popup_position(POPUP_WIDTH, POPUP_HEIGHT)
            .map(|(x, y)| window::Position::Specific(Point::new(x, y)))
            .unwrap_or(window::Position::Centered);

        let (id, open_task) = window::open(window::Settings {
            size: Size::new(POPUP_WIDTH, POPUP_HEIGHT),
            position,
            resizable: false,
            decorations: false,
            transparent: false,
            level: window::Level::AlwaysOnTop,
            icon: load_window_icon(),
            exit_on_close_request: false,
            #[cfg(target_os = "linux")]
            platform_specific: window::settings::PlatformSpecific {
                application_id: "fix-your-grammar".to_string(),
                override_redirect: false,
            },
            ..Default::default()
        });
        self.popup_window = Some(id);

        if captured.trim().is_empty() {
            self.display_text =
                "No text selected. Highlight text and press keybind.".to_string();
            self.corrected_text.clear();
            self.improved_text.clear();
            self.is_loading = false;
            return open_task.discard();
        }

        let provider = self.settings.provider;
        let model = self.settings.active_model().to_string();

        if self.coordinator.should_fetch(&captured, provider, &model) {
            let request_id = self.coordinator.begin_request(&captured, provider, &model);
            self.display_text = captured.clone();
            self.corrected_text.clear();
            self.improved_text.clear();
            self.is_loading = true;

            let client = self.llm_client.clone();
            let settings = self.settings.clone();

            let llm_task = Task::perform(
                async move {
                    client
                        .correct_grammar(&captured, &settings)
                        .await
                        .map_err(|e| e.to_string())
                },
                move |result| Message::GrammarCompleted { request_id, result },
            );

            Task::batch([open_task.discard(), llm_task])
        } else {
            // Cache hit
            self.display_text = self.coordinator.last_text.clone();
            self.corrected_text = self.coordinator.last_corrected.clone();
            self.improved_text = self.coordinator.last_improved.clone();
            self.is_loading = false;
            open_task.discard()
        }
    }

    fn close_popup(&mut self) -> Task<Message> {
        self.selected_card = SelectedCard::None;
        self.is_loading = false;
        if let Some(id) = self.popup_window.take() {
            window::close(id)
        } else {
            Task::none()
        }
    }

    fn open_settings(&mut self) -> Task<Message> {
        self.palette = resolve_palette(self.settings.theme);
        if let Some(id) = self.settings_window {
            return window::gain_focus(id);
        }

        self.draft_settings = self.settings.clone();
        self.recording_keybind = false;
        self.save_feedback = None;
        self.reset_feedback = None;

        let (id, open_task) = window::open(window::Settings {
            size: Size::new(SETTINGS_WIDTH, SETTINGS_HEIGHT),
            position: window::Position::Centered,
            resizable: false,
            decorations: true,
            transparent: false,
            level: window::Level::AlwaysOnTop,
            icon: load_window_icon(),
            exit_on_close_request: false,
            #[cfg(target_os = "linux")]
            platform_specific: window::settings::PlatformSpecific {
                application_id: "fix-your-grammar".to_string(),
                override_redirect: false,
            },
            ..Default::default()
        });
        self.settings_window = Some(id);
        let mut tasks = vec![open_task.discard()];
        if self.draft_settings.provider == Provider::Ollama {
            tasks.push(self.fetch_ollama_models());
        }
        Task::batch(tasks)
    }

    fn fetch_ollama_models(&mut self) -> Task<Message> {
        self.ollama_fetch_seq = self.ollama_fetch_seq.wrapping_add(1);
        let seq = self.ollama_fetch_seq;
        self.ollama_status = OllamaDiscoveryState::Loading;

        let client = self.llm_client.clone();
        let base_url = self.draft_settings.effective_ollama_base_url();

        Task::perform(
            async move {
                client
                    .list_ollama_models(&base_url)
                    .await
                    .map_err(|e| e.to_string())
            },
            move |result| Message::OllamaModelsLoaded { seq, result },
        )
    }
}

fn load_window_icon() -> Option<window::Icon> {
    let img = image::load_from_memory(APP_ICON_PNG).ok()?;
    let rgba = img
        .resize_exact(32, 32, image::imageops::FilterType::Lanczos3)
        .to_rgba8();
    window::icon::from_rgba(rgba.into_raw(), 32, 32).ok()
}

fn platform_event_subscription(
    rx: Arc<Mutex<Option<UnboundedReceiver<PlatformEvent>>>>,
) -> Subscription<Message> {
    struct PlatformSub;
    Subscription::run_with_id(
        std::any::TypeId::of::<PlatformSub>(),
        iced::futures::stream::unfold(rx, |rx_arc| async move {
            let receiver = { rx_arc.lock().ok().and_then(|mut g| g.take()) };
            let mut receiver = receiver?;
            let event = receiver.recv().await?;
            if let Ok(mut guard) = rx_arc.lock() {
                *guard = Some(receiver);
            }
            Some((Message::Platform(event), rx_arc))
        }),
    )
}

fn format_recorded_keybind(key: &Key, modifiers: Modifiers) -> Option<String> {
    use iced::keyboard::key::Named;

    let key_name = match key {
        Key::Character(c) => {
            let s = c.as_str();
            if s == " " {
                "Space".to_string()
            } else {
                s.to_uppercase()
            }
        }
        Key::Named(named) => match named {
            Named::Control | Named::Alt | Named::Shift | Named::Super | Named::Meta => return None,
            Named::Space => "Space".into(),
            Named::Enter => "Enter".into(),
            Named::Tab => "Tab".into(),
            Named::Backspace => "Backspace".into(),
            Named::Delete => "Delete".into(),
            Named::Escape => return None,
            Named::Home => "Home".into(),
            Named::End => "End".into(),
            Named::PageUp => "PageUp".into(),
            Named::PageDown => "PageDown".into(),
            Named::Insert => "Insert".into(),
            Named::ArrowUp => "ArrowUp".into(),
            Named::ArrowDown => "ArrowDown".into(),
            Named::ArrowLeft => "ArrowLeft".into(),
            Named::ArrowRight => "ArrowRight".into(),
            Named::F1 => "F1".into(),
            Named::F2 => "F2".into(),
            Named::F3 => "F3".into(),
            Named::F4 => "F4".into(),
            Named::F5 => "F5".into(),
            Named::F6 => "F6".into(),
            Named::F7 => "F7".into(),
            Named::F8 => "F8".into(),
            Named::F9 => "F9".into(),
            Named::F10 => "F10".into(),
            Named::F11 => "F11".into(),
            Named::F12 => "F12".into(),
            _ => return None,
        },
        Key::Unidentified => return None,
    };

    let mut parts = Vec::new();
    if modifiers.control() {
        parts.push("Ctrl".to_string());
    }
    if modifiers.alt() {
        parts.push("Alt".to_string());
    }
    if modifiers.shift() {
        parts.push("Shift".to_string());
    }
    if modifiers.logo() {
        parts.push("Super".to_string());
    }
    parts.push(key_name);
    Some(parts.join("+"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{DEFAULT_GEMINI_MODEL, DEFAULT_OR_MODEL};
    use tempfile::tempdir;
    use tokio::sync::mpsc;

    fn test_app() -> (GrammarApp, tempfile::TempDir) {
        let dir = tempdir().unwrap();
        let settings_path = dir.path().join("settings.json");
        let (_tx, rx) = mpsc::unbounded_channel();
        let (app, _task) = GrammarApp::new(AppInit {
            settings: Settings::default(),
            settings_path,
            platform_rx: rx,
            hotkey_handle: HotkeyHandle::disabled(),
            open_popup_on_start: false,
            open_settings_on_start: false,
        });
        (app, dir)
    }

    #[test]
    fn switching_provider_and_model_persists_on_save() {
        let (mut app, _dir) = test_app();

        // Change Gemini model via preset
        let _ = app.update(Message::GeminiModelPresetSelected("gemini-2.5-pro".into()));
        assert_eq!(app.draft_settings.gemini_model, "gemini-2.5-pro");

        // Switch to OpenRouter and set custom model
        let _ = app.update(Message::ProviderChanged(Provider::OpenRouter));
        let _ = app.update(Message::OrKeyChanged("sk-or-test".into()));
        let _ = app.update(Message::OrModelChanged("deepseek/deepseek-chat".into()));

        // Save to disk
        let _ = app.update(Message::SaveSettings);
        assert_eq!(app.save_feedback, Some("Saved!"));
        assert_eq!(app.settings.provider, Provider::OpenRouter);
        assert_eq!(app.settings.gemini_model, "gemini-2.5-pro");
        assert_eq!(app.settings.or_model, "deepseek/deepseek-chat");

        // Verify persisted JSON on disk
        let reloaded = Settings::load_from(&app.settings_path);
        assert_eq!(reloaded.provider, Provider::OpenRouter);
        assert_eq!(reloaded.gemini_model, "gemini-2.5-pro");
        assert_eq!(reloaded.or_model, "deepseek/deepseek-chat");
        assert_eq!(reloaded.or_api_key, "sk-or-test");
    }

    #[test]
    fn custom_preset_selection_preserves_custom_model_input() {
        let (mut app, _dir) = test_app();
        let _ = app.update(Message::GeminiModelChanged("gemini-exp-custom".into()));
        let _ = app.update(Message::GeminiModelPresetSelected(
            settings::CUSTOM_MODEL_LABEL.into(),
        ));
        assert_eq!(app.draft_settings.gemini_model, "gemini-exp-custom");
        assert_eq!(app.draft_settings.or_model, DEFAULT_OR_MODEL);
    }

    #[test]
    fn keybind_recording_and_reset_work() {
        let (mut app, _dir) = test_app();
        let (_id, _) = window::open(window::Settings::default());
        app.settings_window = Some(_id);

        let _ = app.update(Message::StartRecordingKeybind);
        assert!(app.recording_keybind);

        let _ = app.update(Message::KeyPressed(
            Key::Character("g".into()),
            Modifiers::CTRL | Modifiers::SHIFT,
        ));
        assert!(!app.recording_keybind);
        assert_eq!(app.draft_settings.keybind, "Ctrl+Shift+G");

        let _ = app.update(Message::ResetKeybind);
        assert_eq!(app.draft_settings.keybind, DEFAULT_KEYBIND);
        assert_eq!(app.draft_settings.gemini_model, DEFAULT_GEMINI_MODEL);
    }

    #[test]
    fn first_click_previews_correction_and_highlights_card() {
        let (mut app, _dir) = test_app();
        app.display_text = "he go school".into();
        app.corrected_text = "He goes to school.".into();
        app.improved_text = "He is heading to school.".into();

        let _ = app.update(Message::ClickCorrected);
        assert_eq!(app.selected_card, SelectedCard::Corrected);
        assert_eq!(app.display_text, "He goes to school.");

        // Clicking the other card switches preview instead of pasting
        let _ = app.update(Message::ClickImproved);
        assert_eq!(app.selected_card, SelectedCard::Improved);
        assert_eq!(app.display_text, "He is heading to school.");
    }

    #[test]
    fn switching_to_ollama_persists_settings_and_handles_model_discovery() {
        let (mut app, _dir) = test_app();

        let _ = app.update(Message::ProviderChanged(Provider::Ollama));
        assert_eq!(app.ollama_status, OllamaDiscoveryState::Loading);
        let first_seq = app.ollama_fetch_seq;

        // Trigger a refresh so the previous seq becomes stale
        let _ = app.update(Message::RefreshOllamaModels);
        let latest_seq = app.ollama_fetch_seq;
        assert_ne!(first_seq, latest_seq);

        // Stale response must be ignored
        let _ = app.update(Message::OllamaModelsLoaded {
            seq: first_seq,
            result: Ok(vec!["stale-model".into()]),
        });
        assert!(app.ollama_models.is_empty());

        // Latest response populates installed models
        let _ = app.update(Message::OllamaModelsLoaded {
            seq: latest_seq,
            result: Ok(vec!["qwen3-vl:4b".into(), "qwen2.5-coder:7b".into()]),
        });
        assert_eq!(app.ollama_status, OllamaDiscoveryState::Connected(2));
        assert_eq!(
            app.ollama_models,
            vec!["qwen3-vl:4b".to_string(), "qwen2.5-coder:7b".to_string()]
        );

        let _ = app.update(Message::OllamaUrlChanged("127.0.0.1:11434/".into()));
        let _ = app.update(Message::OllamaModelPresetSelected("qwen2.5-coder:7b".into()));
        let _ = app.update(Message::SaveSettings);

        assert_eq!(app.save_feedback, Some("Saved!"));
        let reloaded = Settings::load_from(&app.settings_path);
        assert_eq!(reloaded.provider, Provider::Ollama);
        assert_eq!(reloaded.ollama_base_url, "http://127.0.0.1:11434");
        assert_eq!(reloaded.ollama_model, "qwen2.5-coder:7b");
    }
}
