use super::{WidgetStyle, card::Caption, press};
use crate::{Icon, focus, icon};
use egui::{Align2, Color32, Id, Response, Role, Ui, Widget, WidgetInfo, vec2};
use std::{fmt::Debug, hash::Hash};

const ICON: f32 = 23.0;

/// A place for files. It lights up while files are held over the window, and a click opens
/// the file dialog of the application. Files dropped anywhere in the window are in
/// `ui.input(|i| i.raw.dropped_files.clone())`.
#[must_use]
pub struct DropZone<'a> {
    key: Id,
    title: &'a str,
    note: &'a str,
    style: WidgetStyle,
}
impl<'a> DropZone<'a> {
    pub fn new(key: impl Hash + Debug, title: &'a str) -> Self {
        Self {
            key: Id::unique(key),
            title,
            note: "",
            style: WidgetStyle::default(),
        }
    }
    /// What a click does, or what has been chosen.
    pub fn note(mut self, words: &'a str) -> Self {
        self.note = words;
        self
    }
    pub fn style(mut self, style: WidgetStyle) -> Self {
        self.style = style;
        self
    }
}
impl Widget for DropZone<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let s = self.style.resolve(ui);
        let area = s.area(ui, s.m.drop_zone);
        let caption = Caption {
            title: self.title,
            note: self.note,
            width: (area.width() - 2.0 * s.m.card_padding).max(0.0),
        };
        let response = press(ui, ui.make_persistent_id(("drop", self.key)), area, true);
        let label = || WidgetInfo::labeled(Role::Button, ui.is_enabled(), caption.words());
        response.widget_info(label);
        let holds_files = ui.is_enabled() && ui.input(|i| !i.raw.hovered_files.is_empty());
        let goal = if holds_files { 1.0 } else { 0.0 };
        let lit = s.animate(ui, response.id.with("files"), goal);
        if !ui.is_rect_visible(area) || !area.is_positive() {
            return response;
        }
        let fill = s.t.surface.lerp_to_gamma(s.t.border, lit);
        let fill = fill.lerp_to_gamma(Color32::WHITE, s.feedback(ui, &response));
        ui.painter().rect_filled(area, s.m.card_radius, fill);

        let height = ICON + s.t.gap + caption.height(ui, s.t);
        let top = area.center() - vec2(0.0, height / 2.0);
        let center = top + vec2(0.0, ICON / 2.0);
        icon(ui.painter(), Icon::Plus, center, ICON, s.t.ink);
        let below = top + vec2(0.0, ICON + s.t.gap);
        caption.paint(ui, s.t, below, Align2::CENTER_TOP);
        focus(ui, &response, s.m.card_radius);
        response
    }
}
