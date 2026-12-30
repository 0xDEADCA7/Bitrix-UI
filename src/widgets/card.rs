use super::Tokens;
use crate::{GAP, Metrics, Text, text};
use egui::{
    Align2, Frame, Margin, Pos2, Rect, Role, Sense, Ui, WidgetInfo, epaint::MarginF32, pos2, vec2,
};

const TITLE_SIZE: f32 = 15.0;
/// Space between the title and the note under it.
const LINE_GAP: f32 = 2.0;
const NOTE_ROWS: usize = 2;
/// How far tracks and dividers rise above a control that already lies on a card.
const LIFT: f32 = 0.2;

/// A title with a muted note under it.
#[derive(Clone, Copy)]
pub(super) struct Caption<'a> {
    pub title: &'a str,
    pub note: &'a str,
    pub width: f32,
}
impl<'a> Caption<'a> {
    fn title(self, t: Tokens) -> Text<'a> {
        text(self.title)
            .size(TITLE_SIZE)
            .weight(500.0)
            .color(t.ink)
            .width(self.width)
    }
    fn note(self, t: Tokens) -> Text<'a> {
        text(self.note)
            .size(t.font_size)
            .color(t.muted)
            .width(self.width)
            .rows(NOTE_ROWS)
    }
    /// What a screen reader announces.
    pub fn words(self) -> String {
        [self.title, self.note].join(" ").trim_end().to_owned()
    }
    pub fn height(self, ui: &Ui, t: Tokens) -> f32 {
        let title = self.title(t).measure(ui.painter()).y;
        if self.note.is_empty() {
            return title;
        }
        title + LINE_GAP + self.note(t).measure(ui.painter()).y
    }
    /// `align` is the side of the text that stands at `top`.
    pub fn paint(self, ui: &Ui, t: Tokens, top: Pos2, align: Align2) {
        let title = self.title(t).at(ui.painter(), top, align);
        if !self.note.is_empty() {
            let below = pos2(top.x, title.bottom() + LINE_GAP);
            self.note(t).at(ui.painter(), below, align);
        }
    }
}

/// A block of a screen on its own surface. Widgets of the layout API inside it are one layer
/// lighter, so that they do not merge with the card.
#[derive(Clone, Copy, Default)]
#[must_use]
pub struct Card {
    rows: bool,
}
impl Card {
    pub fn new() -> Self {
        Self::default()
    }
    /// For a list of [`Setting`]: the rows touch each other and the upper and lower edges.
    pub fn rows(mut self) -> Self {
        self.rows = true;
        self
    }
    pub fn show<R>(self, ui: &mut Ui, body: impl FnOnce(&mut Ui) -> R) -> R {
        let t = Tokens::current(ui);
        let m = Metrics::current(ui.ctx());
        let mut margin = MarginF32::same(m.card_padding.min(ui.available_width() / 2.0));
        if self.rows {
            (margin.top, margin.bottom) = (0.0, 0.0);
        }
        let inside = Tokens {
            surface: t.border,
            border: t.border.lerp_to_gamma(t.muted, LIFT),
            ..t
        };
        Frame::NONE
            .fill(t.surface)
            .corner_radius(m.card_radius)
            .inner_margin(Margin::from(margin))
            .show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                if self.rows {
                    ui.spacing_mut().item_spacing.y = 0.0;
                }
                inside.scope(ui, body)
            })
            .inner
    }
}

/// One row of settings: a title and a note on the left, a place for the control on the right.
#[derive(Clone, Copy)]
#[must_use]
pub struct Setting<'a> {
    title: &'a str,
    note: &'a str,
    control: f32,
}
impl<'a> Setting<'a> {
    pub fn new(title: &'a str) -> Self {
        Self {
            title,
            note: "",
            control: 0.0,
        }
    }
    /// Up to two lines under the title. They make the row taller.
    pub fn note(mut self, words: &'a str) -> Self {
        self.note = words;
        self
    }
    /// Width to keep free for the control.
    pub fn control(mut self, width: f32) -> Self {
        self.control = width;
        self
    }
    /// Returns the place of the control. It ends at the right edge of the row.
    pub fn show(self, ui: &mut Ui) -> Rect {
        let t = Tokens::current(ui);
        let m = Metrics::current(ui.ctx());
        let height = if self.note.is_empty() {
            m.row
        } else {
            m.tall_row
        };
        let size = vec2(ui.available_width().max(0.0), height);
        let (area, _) = ui.allocate_exact_size(size, Sense::hover());
        let control = vec2(self.control.clamp(0.0, area.width()), t.height);
        let place = Align2::RIGHT_CENTER.anchor_size(area.right_center(), control);

        let words = area.with_max_x((place.left() - GAP).max(area.left()));
        let caption = Caption {
            title: self.title,
            note: self.note,
            width: words.width(),
        };
        let response = ui.interact(words, ui.auto_id_with("setting"), Sense::hover());
        let label = || WidgetInfo::labeled(Role::Label, ui.is_enabled(), caption.words());
        response.widget_info(label);
        if ui.is_rect_visible(area) && words.is_positive() {
            let top = words.center().y - caption.height(ui, t) / 2.0;
            caption.paint(ui, t, pos2(words.left(), top), Align2::LEFT_TOP);
        }
        place
    }
}
