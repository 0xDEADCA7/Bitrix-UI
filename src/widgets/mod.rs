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
pub(crate) use tabs::indexed_tabs;
pub use tabs::*;
pub use visual::WidgetStyle;

use crate::{ControlStyle, Theme};
use egui::{Color32, Id, Rect, Response, Sense, Ui, UiBuilder, UiStackInfo, vec2};

/// Resolved semantic colors and metrics for a subtree of layout-aware widgets.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tokens {
    pub accent: Color32,
    pub ink: Color32,
    pub muted: Color32,
    pub surface: Color32,
    pub border: Color32,
    pub background: Color32,
    pub height: f32,
    pub gap: f32,
    pub radius: u8,
    pub font_size: f32,
}
impl Tokens {
    const TAG: &'static str = "bitrix.tokens";

    pub fn from_theme(t: &Theme) -> Self {
        Self {
            accent: t.text,
            ink: t.text,
            muted: t.muted,
            surface: t.surface,
            border: t.raised,
            background: t.background,
            height: crate::buttons::SEGMENT_HEIGHT,
            gap: 10.0,
            radius: crate::buttons::SEGMENT_RADIUS,
            font_size: crate::buttons::SEGMENT_FONT,
        }
    }

    pub fn current(ui: &Ui) -> Self {
        ui.stack()
            .iter()
            .find_map(|s| s.tags().get_downcast::<Self>(Self::TAG))
            .copied()
            .unwrap_or_else(|| Self::from_theme(&Theme::current(ui.ctx())))
    }

    /// Scope a palette or density without mutating the shared egui context.
    pub fn scope<R>(self, ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> R {
        let stack = UiStackInfo::default().with_tag_value(Self::TAG, self);
        ui.scope_builder(UiBuilder::new().ui_stack_info(stack), add)
            .inner
    }

    pub fn control_style(self) -> ControlStyle {
        ControlStyle {
            size: self.font_size,
            radius: self.radius,
            gap: self.gap,
            ink: Some(self.ink),
            accent: Some(self.accent),
            ..Default::default()
        }
    }
}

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
