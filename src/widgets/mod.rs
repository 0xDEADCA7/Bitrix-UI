//! Layout-aware egui widgets. Pass values by reference, and keys independent of labels.
mod actions;
mod audio;
mod avatar;
mod card;
mod charts;
mod collection;
mod counter;
mod dials;
mod drop;
mod fields;
mod media;
mod menu;
mod pin;
mod status;
mod table;
mod tabs;
mod visual;

pub use actions::*;
pub use audio::*;
pub use avatar::*;
pub use card::{Card, Setting};
pub use charts::*;
pub use collection::*;
pub use counter::*;
pub use dials::*;
pub use drop::*;
pub use fields::*;
pub use media::*;
pub use menu::*;
pub use pin::*;
pub use status::*;
pub use table::*;
pub use tabs::*;
pub use visual::WidgetStyle;

pub use crate::tokens::Tokens;
use egui::{Id, Rect, Response, Sense, Ui, vec2};

fn reserve(ui: &mut Ui, width: Option<f32>, height: f32) -> Rect {
    let available = ui.available_width().max(0.0);
    let width = width.unwrap_or(available).clamp(0.0, available);
    ui.allocate_exact_size(vec2(width, height.max(1.0)), Sense::hover())
        .0
}

fn press(ui: &Ui, id: Id, area: Rect, enabled: bool) -> Response {
    let active = enabled && ui.is_enabled();
    let r = ui.interact(
        area,
        id,
        if active {
            Sense::click()
        } else {
            Sense::hover()
        },
    );
    if active {
        if r.gained_focus() && !ui.clip_rect().contains_rect(area) {
            ui.scroll_to_rect(area, None);
        }
        r.on_hover_cursor(egui::CursorIcon::PointingHand)
    } else {
        if r.has_focus() {
            r.surrender_focus();
        }
        r
    }
}
