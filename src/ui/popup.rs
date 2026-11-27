use crate::ui::theme::{AppPalette, FONT_MONO, FONT_UI, FONT_UI_BOLD, FONT_UI_MEDIUM, FONT_UI_SEMIBOLD};
use crate::ui::{GrammarApp, Message, SelectedCard};
use iced::widget::{button, column, container, horizontal_space, row, scrollable, text, Space};
use iced::{Alignment, Border, Color, Element, Length, Shadow, Vector};

fn truncate_preview(input: &str, max_chars: usize) -> String {
    let mut chars = input.chars();
    let prefix: String = chars.by_ref().take(max_chars).collect();
    if chars.next().is_some() {
        format!("{prefix}...")
    } else {
        prefix
    }
}

/// Animated 3-dot wave loader with smooth size/opacity contrast.
fn wave_dots<'a>(tick: usize, accent: Color, muted: Color) -> Element<'a, Message> {
    let phase = tick % 6;
    let dots = (0..3).map(|i| {
        let active = phase == i * 2 || phase == i * 2 + 1;
        let dot_size = if active { 11.0 } else { 8.0 };
        let dot_color = if active {
            accent
        } else {
            Color { a: 0.40, ..muted }
        };
        container(Space::new(dot_size, dot_size))
            .width(Length::Fixed(dot_size))
            .height(Length::Fixed(dot_size))
            .style(move |_theme| container::Style {
                background: Some(dot_color.into()),
                border: Border {
                    radius: (dot_size / 2.0).into(),
                    ..Default::default()
                },
                ..Default::default()
            })
            .into()
    });

    row(dots).spacing(7).align_y(Alignment::Center).into()
}

/// Smooth sliding accent progress bar displayed at the top of the popup while loading.
fn loading_progress_bar<'a>(tick: usize, palette: AppPalette) -> Element<'a, Message> {
    const SEGMENTS: usize = 8;
    let pos = tick % SEGMENTS;
    let next = (pos + 1) % SEGMENTS;

    let cells = (0..SEGMENTS).map(|i| {
        let color = if i == pos {
            palette.accent
        } else if i == next {
            palette.secondary_accent
        } else {
            Color {
                a: 0.16,
                ..palette.accent
            }
        };
        container(Space::new(Length::Fill, Length::Fixed(3.5)))
            .width(Length::FillPortion(1))
            .height(Length::Fixed(3.5))
            .style(move |_theme| container::Style {
                background: Some(color.into()),
                border: Border {
                    radius: 2.0.into(),
                    ..Default::default()
                },
                ..Default::default()
            })
            .into()
    });

    row(cells).spacing(3).width(Length::Fill).into()
}

pub fn view(app: &GrammarApp) -> Element<'_, Message> {
    let p = app.palette;

    // Header row: active provider/model pill + clear status / shortcut hint
    let model_pill = container(
        text(format!(
            "{} · {}",
            app.settings.provider,
            app.settings.active_model()
        ))
        .font(FONT_UI_SEMIBOLD)
        .size(11.5)
        .color(p.accent_deep),
    )
    .padding([4, 10])
    .style(move |_theme| container::Style {
        background: Some(p.badge_corrected_bg.into()),
        border: Border {
            color: p.inner_border,
            width: 1.0,
            radius: 999.0.into(),
        },
        ..Default::default()
    });

    let header_right: Element<'_, Message> = if app.is_loading {
        row![
            wave_dots(app.loading_tick, p.accent, p.muted),
            text(format!("Correcting with {}...", app.settings.active_model()))
                .font(FONT_UI_MEDIUM)
                .size(12)
                .color(p.accent_deep),
        ]
        .spacing(8)
        .align_y(Alignment::Center)
        .into()
    } else if app.selected_card != SelectedCard::None {
        text("Click again to paste · Esc to close")
            .font(FONT_UI_SEMIBOLD)
            .size(11.5)
            .color(p.accent_deep)
            .into()
    } else {
        text("Click once to preview · twice to paste · Esc")
            .font(FONT_UI_MEDIUM)
            .size(11.5)
            .color(p.muted)
            .into()
    };

    let header = row![model_pill, horizontal_space(), header_right]
        .align_y(Alignment::Center)
        .width(Length::Fill);

    // Selected / previewed text box (JetBrainsMono Nerd Font, high contrast)
    let is_empty = app.display_text.is_empty();
    let is_error = app.display_text.starts_with("LLM Error:");
    let text_color = if is_error {
        p.danger
    } else if is_empty {
        p.muted
    } else {
        p.text
    };

    let preview_label = match app.selected_card {
        SelectedCard::None => "SELECTED TEXT",
        SelectedCard::Corrected => "PREVIEW · CORRECTED",
        SelectedCard::Improved => "PREVIEW · IMPROVED",
    };

    let selected_box = container(
        column![
            text(preview_label)
                .font(FONT_UI_BOLD)
                .size(10)
                .color(if app.selected_card != SelectedCard::None {
                    p.accent_deep
                } else {
                    p.muted
                }),
            scrollable(
                text(if is_empty {
                    "No text selected. Highlight text and press your hotkey."
                } else {
                    &app.display_text
                })
                .font(FONT_MONO)
                .size(14)
                .line_height(1.45)
                .color(text_color),
            )
            .height(Length::Fill),
        ]
        .spacing(5),
    )
    .width(Length::Fill)
    .height(Length::Fixed(132.0))
    .padding([10, 14])
    .style(move |_theme| container::Style {
        background: Some(p.card_bg.into()),
        border: Border {
            color: if app.selected_card != SelectedCard::None {
                p.selected_border
            } else {
                p.inner_border
            },
            width: if app.selected_card != SelectedCard::None {
                1.5
            } else {
                1.0
            },
            radius: 12.0.into(),
        },
        ..Default::default()
    });

    // Two suggestion cards side by side
    let corrected_btn = suggestion_card(
        "Corrected",
        p.accent_deep,
        p.badge_corrected_bg,
        &app.corrected_text,
        app.is_loading,
        app.loading_tick,
        app.selected_card == SelectedCard::Corrected,
        p,
        Message::ClickCorrected,
    );

    let improved_btn = suggestion_card(
        "Improved",
        p.secondary_accent,
        p.badge_improved_bg,
        &app.improved_text,
        app.is_loading,
        app.loading_tick,
        app.selected_card == SelectedCard::Improved,
        p,
        Message::ClickImproved,
    );

    let button_row = row![corrected_btn, improved_btn]
        .spacing(12)
        .width(Length::Fill)
        .height(Length::Fill);

    let mut content_col = column![header].spacing(10).width(Length::Fill).height(Length::Fill);
    if app.is_loading {
        content_col = content_col.push(loading_progress_bar(app.loading_tick, p));
    }
    content_col = content_col.push(selected_box).push(button_row);

    let outer_card = container(content_col)
        .width(Length::Fill)
        .height(Length::Fill)
        .padding(16)
        .style(move |_theme| container::Style {
            background: Some(p.popup_bg.into()),
            border: Border {
                color: p.outer_border,
                width: 1.5,
                radius: 16.0.into(),
            },
            shadow: Shadow {
                color: p.shadow,
                offset: Vector::new(0.0, 6.0),
                blur_radius: 18.0,
            },
            ..Default::default()
        });

    container(outer_card)
        .width(Length::Fill)
        .height(Length::Fill)
        .padding(5)
        .into()
}

#[allow(clippy::too_many_arguments)]
fn suggestion_card<'a>(
    label: &'static str,
    badge_fg: Color,
    badge_bg: Color,
    content: &'a str,
    is_loading: bool,
    loading_tick: usize,
    is_selected: bool,
    p: AppPalette,
    on_press: Message,
) -> Element<'a, Message> {
    let badge = container(
        text(if is_selected {
            format!("✓ {label}")
        } else {
            label.to_string()
        })
        .font(FONT_UI_BOLD)
        .size(11.5)
        .color(badge_fg),
    )
    .padding([3, 9])
    .style(move |_theme| container::Style {
        background: Some(badge_bg.into()),
        border: Border {
            radius: 999.0.into(),
            ..Default::default()
        },
        ..Default::default()
    });

    let body: Element<'a, Message> = if is_loading {
        column![
            badge,
            container(
                column![
                    wave_dots(loading_tick, badge_fg, p.muted),
                    text("Generating...")
                        .font(FONT_UI_MEDIUM)
                        .size(12.5)
                        .color(p.muted),
                ]
                .spacing(8)
                .align_x(Alignment::Center)
            )
            .width(Length::Fill)
            .height(Length::Fill)
            .center_x(Length::Fill)
            .center_y(Length::Fill),
        ]
        .spacing(8)
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
    } else if content.is_empty() {
        column![
            badge,
            container(text("—").font(FONT_UI_MEDIUM).size(18).color(p.muted))
                .width(Length::Fill)
                .height(Length::Fill)
                .center_x(Length::Fill)
                .center_y(Length::Fill),
        ]
        .spacing(8)
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
    } else {
        column![
            badge,
            text(truncate_preview(content, 140))
                .font(FONT_UI)
                .size(14)
                .line_height(1.38)
                .color(p.text),
        ]
        .spacing(8)
        .align_x(Alignment::Start)
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
    };

    button(body)
        .width(Length::FillPortion(1))
        .height(Length::Fill)
        .padding([11, 13])
        .on_press(on_press)
        .style(move |_theme, status| {
            let bg = match status {
                button::Status::Hovered => p.card_hover_bg,
                button::Status::Pressed => p.card_pressed_bg,
                _ => p.card_bg,
            };
            let border_color = if is_selected {
                p.selected_border
            } else {
                p.inner_border
            };
            button::Style {
                background: Some(bg.into()),
                text_color: p.text,
                border: Border {
                    color: border_color,
                    width: if is_selected { 2.0 } else { 1.0 },
                    radius: 12.0.into(),
                },
                ..Default::default()
            }
        })
        .into()
}
