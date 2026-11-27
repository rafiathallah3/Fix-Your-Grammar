use crate::config::{Provider, DEFAULT_GEMINI_MODEL, DEFAULT_OR_MODEL};
use crate::ui::{GrammarApp, Message};
use iced::widget::{button, checkbox, column, container, pick_list, row, scrollable, text, text_input};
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

fn selected_preset(provider: Provider, current_model: &str) -> String {
    let trimmed = current_model.trim();
    if provider.preset_models().contains(&trimmed) {
        trimmed.to_string()
    } else {
        CUSTOM_MODEL_LABEL.to_string()
    }
}

pub fn view(app: &GrammarApp) -> Element<'_, Message> {
    let draft = &app.draft_settings;

    let provider_section = column![
        label("Provider"),
        pick_list(
            Provider::ALL.as_slice(),
            Some(draft.provider),
            Message::ProviderChanged,
        )
        .width(Length::Fill)
        .padding(8),
    ]
    .spacing(4);

    let provider_fields: Element<'_, Message> = match draft.provider {
        Provider::Gemini => {
            let presets = preset_options(Provider::Gemini);
            let current_preset = selected_preset(Provider::Gemini, &draft.gemini_model);
            column![
                label("Gemini API Key"),
                text_input("Enter your Gemini API key", &draft.gemini_api_key)
                    .secure(true)
                    .padding(8)
                    .on_input(Message::GeminiKeyChanged),
                label("Gemini Model Preset"),
                pick_list(presets, Some(current_preset), Message::GeminiModelPresetSelected)
                    .width(Length::Fill)
                    .padding(8),
                label("Gemini Model ID"),
                text_input(
                    &format!("e.g. {DEFAULT_GEMINI_MODEL}"),
                    &draft.gemini_model,
                )
                .padding(8)
                .on_input(Message::GeminiModelChanged),
            ]
            .spacing(6)
            .into()
        }
        Provider::OpenRouter => {
            let presets = preset_options(Provider::OpenRouter);
            let current_preset = selected_preset(Provider::OpenRouter, &draft.or_model);
            column![
                label("OpenRouter API Key"),
                text_input("Enter your OpenRouter API key", &draft.or_api_key)
                    .secure(true)
                    .padding(8)
                    .on_input(Message::OrKeyChanged),
                label("OpenRouter Model Preset"),
                pick_list(presets, Some(current_preset), Message::OrModelPresetSelected)
                    .width(Length::Fill)
                    .padding(8),
                label("OpenRouter Model ID"),
                text_input(&format!("e.g. {DEFAULT_OR_MODEL}"), &draft.or_model)
                    .padding(8)
                    .on_input(Message::OrModelChanged),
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
        label("Global Keybind (Windows / Linux X11)"),
        row![
            button(
                text(keybind_display)
                    .size(14)
                    .color(Color::from_rgb8(0xe5, 0xe7, 0xeb)),
            )
            .width(Length::Fill)
            .padding(8)
            .on_press(Message::StartRecordingKeybind)
            .style(move |_theme, _status| button::Style {
                background: Some(Color::from_rgb8(0x0b, 0x12, 0x20).into()),
                border: Border {
                    color: if app.recording_keybind {
                        Color::from_rgb8(0x3b, 0x82, 0xf6)
                    } else {
                        Color::from_rgb8(0x37, 0x41, 0x51)
                    },
                    width: if app.recording_keybind { 1.5 } else { 1.0 },
                    radius: 8.0.into(),
                },
                ..Default::default()
            }),
            button(text("✕").size(14))
                .padding([8, 12])
                .on_press(Message::ResetKeybind)
                .style(secondary_button_style),
        ]
        .spacing(8)
        .align_y(Alignment::Center),
        text("On Wayland, bind your compositor shortcut to `fix-your-grammar --toggle`")
            .size(11)
            .color(Color::from_rgb8(0x6b, 0x72, 0x80)),
    ]
    .spacing(4);

    let auto_launch_row = checkbox("Launch on startup", draft.auto_launch)
        .on_toggle(Message::AutoLaunchToggled)
        .text_size(14);

    let actions = row![
        button(text(app.reset_feedback.unwrap_or("Reset Main Window")).size(14))
            .padding([9, 14])
            .on_press(Message::ResetMainWindow)
            .style(secondary_button_style),
        button(text(app.save_feedback.unwrap_or("Save")).size(14))
            .padding([9, 18])
            .on_press(Message::SaveSettings)
            .style(primary_button_style),
    ]
    .spacing(10)
    .align_y(Alignment::Center);

    let card = container(
        scrollable(
            column![
                text("Settings")
                    .size(20)
                    .color(Color::from_rgb8(0xf9, 0xfa, 0xfb)),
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
    .style(|_theme| container::Style {
        background: Some(Color::from_rgb8(0x11, 0x18, 0x27).into()),
        border: Border {
            color: Color::from_rgb8(0x1f, 0x29, 0x37),
            width: 1.0,
            radius: 12.0.into(),
        },
        ..Default::default()
    });

    container(card)
        .width(Length::Fill)
        .height(Length::Fill)
        .padding(12)
        .style(|_theme| container::Style {
            background: Some(Color::from_rgb8(0x0f, 0x17, 0x2a).into()),
            ..Default::default()
        })
        .into()
}

fn label(text_str: &str) -> Element<'_, Message> {
    text(text_str)
        .size(13)
        .color(Color::from_rgb8(0xcb, 0xd5, 0xe1))
        .into()
}

fn secondary_button_style(_theme: &iced::Theme, status: button::Status) -> button::Style {
    let bg = match status {
        button::Status::Hovered => Color::from_rgb8(0x37, 0x41, 0x51),
        _ => Color::from_rgb8(0x1f, 0x29, 0x37),
    };
    button::Style {
        background: Some(bg.into()),
        text_color: Color::from_rgb8(0xf9, 0xfa, 0xfb),
        border: Border {
            radius: 8.0.into(),
            ..Default::default()
        },
        ..Default::default()
    }
}

fn primary_button_style(_theme: &iced::Theme, status: button::Status) -> button::Style {
    let bg = match status {
        button::Status::Hovered => Color::from_rgb8(0x25, 0x63, 0xeb),
        _ => Color::from_rgb8(0x3b, 0x82, 0xf6),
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
