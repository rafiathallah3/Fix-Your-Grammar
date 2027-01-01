use crate::config::{
    Provider, ThemePreference, DEFAULT_GEMINI_MODEL, DEFAULT_OLLAMA_BASE_URL, DEFAULT_OLLAMA_MODEL,
    DEFAULT_OR_MODEL, OLLAMA_MODEL_PRESETS,
};
use crate::ui::theme::{AppPalette, FONT_UI, FONT_UI_BOLD, FONT_UI_MEDIUM, FONT_UI_SEMIBOLD};
use crate::ui::{GrammarApp, Message, OllamaDiscoveryState};
use iced::widget::{
    button, checkbox, column, container, pick_list, row, scrollable, text, text_input,
};
use iced::{Alignment, Border, Color, Element, Length};

pub const CUSTOM_MODEL_LABEL: &str = "Custom...";

fn preset_options(provider: Provider) -> Vec<String> {
    let mut list: Vec<String> = provider
        .preset_models()
        .iter()
        .map(|s| (*s).to_string())
        .collect();
    list.push(CUSTOM_MODEL_LABEL.to_string());
    list
}

fn ollama_preset_options(discovered: &[String]) -> Vec<String> {
    let mut list: Vec<String> = if !discovered.is_empty() {
        discovered.to_vec()
    } else {
        OLLAMA_MODEL_PRESETS
            .iter()
            .map(|s| (*s).to_string())
            .collect()
    };
    list.push(CUSTOM_MODEL_LABEL.to_string());
    list
}

fn selected_preset(provider: Provider, current_model: &str) -> String {
    let trimmed = current_model.trim();
    if provider.preset_models().contains(&trimmed) {
        trimmed.to_string()
    } else {
        CUSTOM_MODEL_LABEL.to_string()
    }
}

fn selected_from_options(options: &[String], current_model: &str) -> String {
    let trimmed = current_model.trim();
    if !trimmed.is_empty()
        && trimmed != CUSTOM_MODEL_LABEL
        && options.iter().any(|opt| opt == trimmed)
    {
        trimmed.to_string()
    } else {
        CUSTOM_MODEL_LABEL.to_string()
    }
}

pub fn view(app: &GrammarApp) -> Element<'_, Message> {
    let draft = &app.draft_settings;
    let p = app.palette;

    let title_row = row![
        text("Settings")
            .font(FONT_UI_BOLD)
            .size(21)
            .color(p.text),
        container(
            text(p.name)
                .font(FONT_UI_SEMIBOLD)
                .size(11.5)
                .color(p.accent_deep),
        )
        .padding([3, 10])
        .style(move |_theme| container::Style {
            background: Some(p.badge_corrected_bg.into()),
            border: Border {
                color: p.inner_border,
                width: 1.0,
                radius: 999.0.into(),
            },
            ..Default::default()
        }),
    ]
    .spacing(10)
    .align_y(Alignment::Center);

    let theme_section = column![
        label("Appearance / Theme", p),
        pick_list(
            ThemePreference::ALL.as_slice(),
            Some(draft.theme),
            Message::ThemeChanged,
        )
        .width(Length::Fill)
        .padding(9),
    ]
    .spacing(4);

    let provider_section = column![
        label("AI Provider", p),
        pick_list(
            Provider::ALL.as_slice(),
            Some(draft.provider),
            Message::ProviderChanged,
        )
        .width(Length::Fill)
        .padding(9),
    ]
    .spacing(4);

    let provider_fields: Element<'_, Message> = match draft.provider {
        Provider::Gemini => {
            let presets = preset_options(Provider::Gemini);
            let current_preset = selected_preset(Provider::Gemini, &draft.gemini_model);
            column![
                label("Gemini API Key", p),
                text_input("Enter your Gemini API key", &draft.gemini_api_key)
                    .secure(true)
                    .padding(9)
                    .on_input(Message::GeminiKeyChanged),
                label("Gemini Model Preset", p),
                pick_list(
                    presets,
                    Some(current_preset),
                    Message::GeminiModelPresetSelected
                )
                .width(Length::Fill)
                .padding(9),
                label("Gemini Model ID", p),
                text_input(
                    &format!("e.g. {DEFAULT_GEMINI_MODEL}"),
                    &draft.gemini_model,
                )
                .padding(9)
                .on_input(Message::GeminiModelChanged),
            ]
            .spacing(6)
            .into()
        }
        Provider::OpenRouter => {
            let presets = preset_options(Provider::OpenRouter);
            let current_preset = selected_preset(Provider::OpenRouter, &draft.or_model);
            column![
                label("OpenRouter API Key", p),
                text_input("Enter your OpenRouter API key", &draft.or_api_key)
                    .secure(true)
                    .padding(9)
                    .on_input(Message::OrKeyChanged),
                label("OpenRouter Model Preset", p),
                pick_list(presets, Some(current_preset), Message::OrModelPresetSelected)
                    .width(Length::Fill)
                    .padding(9),
                label("OpenRouter Model ID", p),
                text_input(&format!("e.g. {DEFAULT_OR_MODEL}"), &draft.or_model)
                    .padding(9)
                    .on_input(Message::OrModelChanged),
            ]
            .spacing(6)
            .into()
        }
        Provider::Ollama => {
            let presets = ollama_preset_options(&app.ollama_models);
            let current_preset = selected_from_options(&presets, &draft.ollama_model);
            let (status_text, status_color) = match app.ollama_status {
                OllamaDiscoveryState::Idle => (
                    format!("Default: {DEFAULT_OLLAMA_BASE_URL} (or OLLAMA_HOST)"),
                    p.muted,
                ),
                OllamaDiscoveryState::Loading => {
                    ("Checking local Ollama...".to_string(), p.muted)
                }
                OllamaDiscoveryState::Connected(0) => (
                    "Connected · no models pulled yet (showing fallback presets)".to_string(),
                    p.muted,
                ),
                OllamaDiscoveryState::Connected(1) => (
                    "Connected · 1 installed model found".to_string(),
                    p.success,
                ),
                OllamaDiscoveryState::Connected(n) => (
                    format!("Connected · {n} installed models found"),
                    p.success,
                ),
                OllamaDiscoveryState::Offline => (
                    "Ollama not reachable — showing fallback presets".to_string(),
                    p.danger,
                ),
            };

            column![
                label("Ollama Base URL", p),
                row![
                    text_input(
                        &format!("{DEFAULT_OLLAMA_BASE_URL} (or OLLAMA_HOST)"),
                        &draft.ollama_base_url,
                    )
                    .padding(9)
                    .on_input(Message::OllamaUrlChanged),
                    button(text("Refresh").font(FONT_UI_SEMIBOLD).size(13))
                        .padding([9, 12])
                        .on_press(Message::RefreshOllamaModels)
                        .style(move |t, s| secondary_button_style(t, s, p)),
                ]
                .spacing(8)
                .align_y(Alignment::Center),
                text(status_text)
                    .font(FONT_UI)
                    .size(11.5)
                    .color(status_color),
                label("Ollama Model", p),
                pick_list(
                    presets,
                    Some(current_preset),
                    Message::OllamaModelPresetSelected,
                )
                .width(Length::Fill)
                .padding(9),
                label("Ollama Model ID", p),
                text_input(&format!("e.g. {DEFAULT_OLLAMA_MODEL}"), &draft.ollama_model)
                    .padding(9)
                    .on_input(Message::OllamaModelChanged),
            ]
            .spacing(6)
            .into()
        }
    };

    let keybind_display = if app.recording_keybind {
        "Press desired keys...".to_string()
    } else {
        draft.keybind.clone()
    };

    let keybind_section = column![
        label("Global Keybind (Windows / Linux X11)", p),
        row![
            button(
                text(keybind_display)
                    .font(FONT_UI_MEDIUM)
                    .size(14)
                    .color(p.text),
            )
            .width(Length::Fill)
            .padding(9)
            .on_press(Message::StartRecordingKeybind)
            .style(move |_theme, _status| button::Style {
                background: Some(p.surface_recessed.into()),
                border: Border {
                    color: if app.recording_keybind {
                        p.accent_deep
                    } else {
                        p.inner_border
                    },
                    width: if app.recording_keybind { 1.5 } else { 1.0 },
                    radius: 8.0.into(),
                },
                ..Default::default()
            }),
            button(text("✕").font(FONT_UI_BOLD).size(14))
                .padding([9, 13])
                .on_press(Message::ResetKeybind)
                .style(move |t, s| secondary_button_style(t, s, p)),
        ]
        .spacing(8)
        .align_y(Alignment::Center),
        text("On Hyprland/Wayland, bind your hotkey to `fix-your-grammar`")
            .font(FONT_UI)
            .size(11.5)
            .color(p.muted),
    ]
    .spacing(4);

    let auto_launch_row = checkbox("Launch on startup", draft.auto_launch)
        .on_toggle(Message::AutoLaunchToggled)
        .text_size(14);

    let actions = row![
        button(
            text(app.reset_feedback.unwrap_or("Reset Main Window"))
                .font(FONT_UI_SEMIBOLD)
                .size(13.5)
        )
        .padding([9, 14])
        .on_press(Message::ResetMainWindow)
        .style(move |t, s| secondary_button_style(t, s, p)),
        button(
            text(app.save_feedback.unwrap_or("Save"))
                .font(FONT_UI_SEMIBOLD)
                .size(13.5)
        )
        .padding([9, 20])
        .on_press(Message::SaveSettings)
        .style(move |t, s| primary_button_style(t, s, p)),
    ]
    .spacing(10)
    .align_y(Alignment::Center);

    let card = container(
        scrollable(
            column![
                title_row,
                theme_section,
                provider_section,
                provider_fields,
                keybind_section,
                auto_launch_row,
                container(actions).width(Length::Fill).align_x(Alignment::End),
            ]
            .spacing(12),
        )
        .height(Length::Fill),
    )
    .width(Length::Fill)
    .height(Length::Fill)
    .padding(18)
    .style(move |_theme| container::Style {
        background: Some(p.settings_card_bg.into()),
        border: Border {
            color: p.outer_border,
            width: 1.5,
            radius: 14.0.into(),
        },
        ..Default::default()
    });

    container(card)
        .width(Length::Fill)
        .height(Length::Fill)
        .padding(12)
        .style(move |_theme| container::Style {
            background: Some(p.surface_recessed.into()),
            ..Default::default()
        })
        .into()
}

fn label(text_str: &str, p: AppPalette) -> Element<'_, Message> {
    text(text_str)
        .font(FONT_UI_SEMIBOLD)
        .size(13)
        .color(p.subtext)
        .into()
}

fn secondary_button_style(
    _theme: &iced::Theme,
    status: button::Status,
    p: AppPalette,
) -> button::Style {
    let bg = match status {
        button::Status::Hovered => p.card_pressed_bg,
        _ => p.surface_recessed,
    };
    button::Style {
        background: Some(bg.into()),
        text_color: p.text,
        border: Border {
            color: p.inner_border,
            width: 1.0,
            radius: 8.0.into(),
        },
        ..Default::default()
    }
}

fn primary_button_style(
    _theme: &iced::Theme,
    status: button::Status,
    p: AppPalette,
) -> button::Style {
    let bg = match status {
        button::Status::Hovered => p.accent_deep,
        _ => p.accent,
    };
    button::Style {
        background: Some(bg.into()),
        text_color: Color::WHITE,
        border: Border {
            radius: 8.0.into(),
            ..Default::default()
        },
        ..Default::default()
    }
}
