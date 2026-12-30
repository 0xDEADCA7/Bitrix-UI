//! Dark, minimal egui components for Rust desktop apps.
//!
//! Call [`fonts`] once at startup, then draw widgets such as [`button`], [`switch`] and
//! [`dropdown`] each frame. Colors, typography and timings come from the current [`Theme`].
//!
//! See the [integration guide](https://github.com/0xDEADCA7/Bitrix-UI/blob/main/GUIDE.md) for
//! layout, custom fonts and motion.

mod assets;
mod buttons;
mod controls;
pub mod data;
mod dropdown;
pub mod widgets;
pub use data::{Direction, Page, Sort};
pub use widgets::*;
mod icons;
mod input;
mod paint;
mod qr;
mod theme;
mod tokens;
mod transfer;
mod typography;
mod window;
pub use assets::*;
pub use buttons::*;
pub use controls::*;
pub use dropdown::{DropdownStyle, dropdown};
use egui::{Color32, Rect, pos2, vec2};
pub use icons::*;
pub use paint::{focus, plate};
pub use qr::Qr;
pub use theme::*;
pub use tokens::Tokens;
pub use transfer::*;
pub use typography::{Text, TextLayout, text};
pub use window::WindowFrame;

pub const BG: Color32 = Color32::from_rgb(10, 10, 10);
pub const SURFACE: Color32 = Color32::from_rgb(22, 22, 22);
pub const RAISED: Color32 = Color32::from_rgb(38, 38, 38);
pub const TEXT: Color32 = Color32::from_rgb(244, 244, 244);
pub const MUTED: Color32 = Color32::from_rgb(154, 154, 154);
pub const BAD: Color32 = Color32::from_rgb(255, 138, 117);

pub const W: f32 = 440.0;
pub const H: f32 = 692.0;
pub const X: f32 = 24.0;
pub const FULL: f32 = 392.0;
/// Space between blocks of a screen and between two buttons in a row.
pub const GAP: f32 = 12.0;

pub fn rect(x: f32, y: f32, w: f32, h: f32) -> Rect {
    Rect::from_min_size(pos2(x, y), vec2(w, h))
}

/// Большой квадрат, вокруг которого построен каждый экран.
pub fn square() -> Rect {
    rect(X, 56.0, FULL, FULL)
}

/// Значок приложения без внешних файлов.
pub fn app_icon(size: u32) -> egui::IconData {
    let k = size as f32 / 22.0;
    let cover = |x: f32, y: f32, cx: f32, cy: f32, half: f32, rad: f32| {
        let dx = ((x - cx).abs() - half + rad).max(0.0);
        let dy = ((y - cy).abs() - half + rad).max(0.0);
        (0.5 - ((dx * dx + dy * dy).sqrt() - rad) * k).clamp(0.0, 1.0)
    };
    let mut rgba = Vec::new();
    for y in 0..size {
        for x in 0..size {
            let (u, v) = ((x as f32 + 0.5) / k, (y as f32 + 0.5) / k);
            let a = cover(u, v, 11.0, 11.0, 11.0, 7.0);
            let d = cover(u, v, 14.0, 8.0, 3.0, 2.0);
            let g = (244.0 + (10.0 - 244.0) * d) as u8;
            rgba.extend([g, g, g, (a * 255.0) as u8]);
        }
    }
    egui::IconData {
        rgba,
        width: size,
        height: size,
    }
}

#[cfg(doctest)]
#[doc = include_str!("../GUIDE.md")]
struct Guide;

#[cfg(doctest)]
#[doc = include_str!("../DESIGN_SYSTEM.md")]
struct DesignSystem;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn icon_and_layout() {
        let icon = app_icon(64);
        assert_eq!(icon.rgba.len(), 64 * 64 * 4);
        assert_eq!(square().width(), W - 2.0 * X);
        assert!(Qr::new("https://example.org").is_some());
    }
}
