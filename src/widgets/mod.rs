//! Layout-aware egui widgets. Pass values by reference, and keys independent of labels.
mod avatar;
mod collection;
mod fields;
mod table;
mod tabs;

pub use avatar::*;
pub use collection::*;
pub use fields::*;
pub use table::*;
pub(crate) use tabs::indexed_tabs;
pub use tabs::*;

use crate::{ControlStyle, Effects, Theme};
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
            height: 40.0,
            gap: 10.0,
            radius: 10,
            font_size: 14.0,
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

    pub(super) fn feedback(self, ui: &Ui, response: &Response, selected: bool) -> Color32 {
        let h = Effects::current(ui.ctx()).hover.toggle(
            ui.ctx(),
            response.id.with("feedback"),
            response.enabled() && (response.hovered() || response.has_focus()),
            Theme::current(ui.ctx()).motion.hover,
        );
        let base = if selected {
            self.surface.lerp_to_gamma(self.accent, 0.12)
        } else {
            self.surface
        };
        base.lerp_to_gamma(
            self.accent,
            if response.is_pointer_button_down_on() {
                0.21
            } else {
                0.08 * h
            },
        )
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
