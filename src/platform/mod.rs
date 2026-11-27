pub mod hotkey;

#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "windows")]
mod windows;

#[cfg(target_os = "linux")]
pub use linux::*;
#[cfg(target_os = "windows")]
pub use windows::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlatformEvent {
    TogglePopup,
    OpenSettings,
    Quit,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PasteOutcome {
    AutoPasted,
    CopiedOnly,
}

/// Embedded application icon PNG bytes (used for window and system tray icons).
pub const APP_ICON_PNG: &[u8] = include_bytes!("../../assets/icon.png");

/// Clamps a popup window of `(width, height)` near `(cursor_x, cursor_y)` inside a monitor work area.
#[cfg_attr(not(target_os = "windows"), allow(dead_code))]
pub fn clamp_popup_position(
    cursor_x: f32,
    cursor_y: f32,
    width: f32,
    height: f32,
    work_x: f32,
    work_y: f32,
    work_w: f32,
    work_h: f32,
) -> (f32, f32) {
    let padding = 20.0;
    let mut x = cursor_x - (width / 2.0);
    let mut y = cursor_y - (height / 2.0) - 150.0;

    let min_x = work_x + padding;
    let min_y = work_y + padding;
    let max_x = (work_x + work_w - width - padding).max(min_x);
    let max_y = (work_y + work_h - height - padding).max(min_y);

    x = x.clamp(min_x, max_x);
    y = y.clamp(min_y, max_y);
    (x.round(), y.round())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clamps_popup_within_work_area() {
        // Near top-left corner -> clamped to (20, 20)
        assert_eq!(
            clamp_popup_position(10.0, 10.0, 400.0, 300.0, 0.0, 0.0, 1920.0, 1080.0),
            (20.0, 20.0)
        );
        // Near bottom-right corner -> clamped inside work area
        assert_eq!(
            clamp_popup_position(1910.0, 1070.0, 400.0, 300.0, 0.0, 0.0, 1920.0, 1080.0),
            (1500.0, 760.0)
        );
        // Center -> centered horizontally, 150px above cursor
        assert_eq!(
            clamp_popup_position(960.0, 600.0, 400.0, 300.0, 0.0, 0.0, 1920.0, 1080.0),
            (760.0, 300.0)
        );
    }
}
