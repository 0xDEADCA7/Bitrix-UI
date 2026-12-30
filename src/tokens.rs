//! Semantic colors and sizes. The only source of style for components.
use crate::Theme;
use egui::{Color32, Ui, UiBuilder, UiStackInfo};

// The compact selector sets the default size of every layout-aware widget.
pub(crate) const SEGMENT_HEIGHT: f32 = 38.0;
pub(crate) const SEGMENT_RADIUS: u8 = 14;
pub(crate) const SEGMENT_FONT: f32 = 14.0;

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
            height: SEGMENT_HEIGHT,
            gap: 10.0,
            radius: SEGMENT_RADIUS,
            font_size: SEGMENT_FONT,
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
}
