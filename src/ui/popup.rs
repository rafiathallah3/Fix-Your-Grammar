use crate::ui::{GrammarApp, Message, SelectedCard};
use iced::widget::{button, column, container, row, scrollable, text};
use iced::{Alignment, Border, Color, Element, Font, Length, Shadow, Vector};

fn truncate_preview(input: &str, max_chars: usize) -> String {
    let mut chars = input.chars();
    let prefix: String = chars.by_ref().take(max_chars).collect();
    if chars.next().is_some() {
        format!("{prefix}...")
    } else {
        prefix
    }
}

fn loading_indicator(tick: usize) -> Element<'static, Message> {
    let dots = (0..3).map(|i| {
        let active = i == tick;
        let color = if active {
            Color::from_rgb8(0xf3, 0xf4, 0xf6)
        } else {
            Color::from_rgb8(0x6b, 0x72, 0x80)
        };
        text("●").size(12).color(color).into()
    });
    row(dots).spacing(6).align_y(Alignment::Center).into()
}

pub fn view(app: &GrammarApp) -> Element<'_, Message> {
    let selected_box = container(
        scrollable(
            text(if app.display_text.is_empty() {
                "No text selected"
            } else {
                &app.display_text
            })
            .font(Font::MONOSPACE)
            .size(14)
            .color(if app.display_text.is_empty() {
                Color::from_rgb8(0xa0, 0xae, 0xc0)
            } else {
                Color::from_rgb8(0xf3, 0xf4, 0xf6)
            }),
        )
        .height(Length::Fill),
    )
    .width(Length::Fill)
    .height(Length::Fixed(130.0))
    .padding(12)
    .style(|_theme| container::Style {
        background: Some(Color::from_rgba8(31, 41, 55, 0.92).into()),
        border: Border {
            color: Color::from_rgba8(75, 85, 99, 0.65),
            width: 1.0,
            radius: 12.0.into(),
        },
        ..Default::default()
    });

    let corrected_btn = suggestion_button(
        "Corrected",
        &app.corrected_text,
        app.is_loading,
        app.loading_tick,
        app.selected_card == SelectedCard::Corrected,
        Message::ClickCorrected,
    );

    let improved_btn = suggestion_button(
        "Improved",
        &app.improved_text,
        app.is_loading,
        app.loading_tick,
        app.selected_card == SelectedCard::Improved,
        Message::ClickImproved,
    );

    let button_row = row![corrected_btn, improved_btn]
        .spacing(10)
        .width(Length::Fill)
        .height(Length::Fixed(108.0));

    let footer_text = format!(
        "{} · {}   |   Click once to preview, twice to paste   |   Esc to close",
        app.settings.provider,
        app.settings.active_model()
    );
    let footer = text(footer_text)
        .size(11)
        .color(Color::from_rgb8(0x9c, 0xa3, 0xaf));

    let card = container(
        column![selected_box, button_row, footer]
            .spacing(10)
            .align_x(Alignment::Center),
    )
    .width(Length::Fill)
    .height(Length::Fill)
    .padding(16)
    .style(|_theme| container::Style {
        background: Some(Color::from_rgba8(17, 24, 39, 0.86).into()),
        border: Border {
            color: Color::from_rgba8(55, 65, 81, 0.7),
            width: 1.0,
            radius: 16.0.into(),
        },
        shadow: Shadow {
            color: Color::from_rgba(0.0, 0.0, 0.0, 0.35),
            offset: Vector::new(0.0, 8.0),
            blur_radius: 20.0,
        },
        ..Default::default()
    });

    container(card)
        .width(Length::Fill)
        .height(Length::Fill)
        .padding(4)
        .into()
}

fn suggestion_button<'a>(
    label: &'static str,
    content: &'a str,
    is_loading: bool,
    loading_tick: usize,
    is_selected: bool,
    on_press: Message,
) -> Element<'a, Message> {
    let body: Element<'a, Message> = if is_loading {
        column![
            text(label).size(11).color(Color::from_rgb8(0x93, 0xc5, 0xfd)),
            loading_indicator(loading_tick),
        ]
        .spacing(10)
        .align_x(Alignment::Center)
        .into()
    } else if content.is_empty() {
        column![
            text(label).size(11).color(Color::from_rgb8(0x9c, 0xa3, 0xaf)),
            text("—").size(16).color(Color::from_rgb8(0x9c, 0xa3, 0xaf)),
        ]
        .spacing(6)
        .align_x(Alignment::Center)
        .into()
    } else {
        column![
            text(label).size(11).color(Color::from_rgb8(0x93, 0xc5, 0xfd)),
            text(truncate_preview(content, 85))
                .size(13)
                .color(Color::from_rgb8(0xf9, 0xfa, 0xfb)),
        ]
        .spacing(4)
        .align_x(Alignment::Start)
        .into()
    };

    button(
        container(body)
            .width(Length::Fill)
            .height(Length::Fill)
            .center_x(Length::Fill)
            .center_y(Length::Fill),
    )
    .width(Length::FillPortion(1))
    .height(Length::Fill)
    .padding(10)
    .on_press(on_press)
    .style(move |_theme, status| {
        let bg = match status {
            button::Status::Hovered => Color::from_rgba8(31, 41, 55, 0.96),
            button::Status::Pressed => Color::from_rgba8(17, 24, 39, 1.0),
            _ => Color::from_rgba8(17, 24, 39, 0.85),
        };
        let border_color = if is_selected {
            Color::from_rgb8(0x60, 0xa5, 0xfa)
        } else {
            Color::from_rgba8(75, 85, 99, 0.45)
        };
        button::Style {
            background: Some(bg.into()),
            text_color: Color::from_rgb8(0xf9, 0xfa, 0xfb),
            border: Border {
                color: border_color,
                width: if is_selected { 1.5 } else { 1.0 },
                radius: 10.0.into(),
            },
            ..Default::default()
        }
    })
    .into()
}
