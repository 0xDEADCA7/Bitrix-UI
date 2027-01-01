use super::{
    WidgetStyle, reserve,
    visual::{Skin, drag},
};
use crate::{focus, fraction, paint::focus_rect, text};
use egui::{
    Align2, CursorIcon, Event, Id, Key, PointerButton, Rect, Response, Role, Sense, Ui, Widget,
    WidgetInfo, vec2,
};
use std::{fmt::Debug, hash::Hash, time::Duration};

/// Check Response::changed for completion. A normal click is not confirmation.
#[must_use]
pub struct HoldButton<'a> {
    key: Id,
    label: &'a str,
    hold: Duration,
    style: WidgetStyle,
}
impl<'a> HoldButton<'a> {
    pub fn new(key: impl Hash + Debug, label: &'a str, hold: Duration) -> Self {
        Self {
            key: Id::unique(key),
            label,
            hold,
            style: WidgetStyle::default(),
        }
    }
    pub fn style(mut self, style: WidgetStyle) -> Self {
        self.style = style;
        self
    }
}
#[derive(Clone, Copy, PartialEq)]
enum Source {
    Pointer,
    Key(Key),
}

#[derive(Clone, Copy)]
struct Hold {
    source: Source,
    start: f64,
    fired: bool,
}

impl Hold {
    // A frame may contain both a release and a new press, or an entire trip outside
    // the button. Only a fresh press can start a hold after cancellation.
    fn read(ui: &Ui, r: &Response, now: f64) -> Option<Self> {
        if !r.enabled() {
            return None;
        }
        let mut held = ui.data(|d| d.get_temp::<Hold>(r.id));
        let focused = r.has_focus();
        let bounds = ui
            .ctx()
            .layer_transform_to_global(r.layer_id)
            .map_or(r.interact_rect, |transform| transform * r.interact_rect);
        let start = |source| {
            Some(Self {
                source,
                start: now,
                fired: false,
            })
        };
        ui.input(|input| {
            if !input.focused {
                return None;
            }
            for event in &input.events {
                let source = held.map(|h| h.source);
                match *event {
                    Event::WindowFocused(false) => held = None,
                    Event::PointerButton {
                        button: PointerButton::Primary,
                        pressed,
                        pos,
                        ..
                    } => {
                        if pressed && r.is_pointer_button_down_on() && bounds.contains(pos) {
                            held = start(Source::Pointer);
                        } else if source == Some(Source::Pointer) {
                            held = None;
                        }
                    }
                    Event::PointerMoved(pos)
                        if !bounds.contains(pos) && source == Some(Source::Pointer) =>
                    {
                        held = None
                    }
                    Event::PointerGone if source == Some(Source::Pointer) => held = None,
                    Event::Key {
                        key: key @ (Key::Space | Key::Enter),
                        pressed,
                        repeat: false,
                        ..
                    } => {
                        if pressed && focused {
                            held = start(Source::Key(key));
                        } else if source == Some(Source::Key(key)) {
                            held = None;
                        }
                    }
                    _ => {}
                }
            }
            held.filter(|h| match h.source {
                Source::Pointer => {
                    r.is_pointer_button_down_on()
                        && r.contains_pointer()
                        && input.pointer.primary_down()
                }
                Source::Key(key) => focused && input.key_down(key),
            })
        })
    }
}

impl Widget for HoldButton<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let s = self.style.resolve(ui);
        let area = s.area(ui, s.t.height);
        let id = ui.make_persistent_id(("hold", self.key));
        let mut r = drag(ui, area, id);
        let now = ui.input(|i| i.time);
        let mut part = 0.;
        let mut pending = None;
        if let Some(mut hold) = Hold::read(ui, &r, now) {
            let elapsed = now - hold.start;
            if elapsed >= self.hold.as_secs_f64() {
                if !hold.fired {
                    r.mark_changed();
                    hold.fired = true;
                }
                part = 1.;
            } else {
                part = fraction((elapsed / self.hold.as_secs_f64()) as f32);
                pending = Some(hold.start);
            }
            ui.data_mut(|d| d.insert_temp(id, hold));
        } else {
            ui.data_mut(|d| d.remove::<Hold>(id));
        }
        r.widget_info(|| WidgetInfo::labeled(Role::Button, ui.is_enabled(), self.label));
        let fill = s.t.surface.lerp_to_gamma(s.t.ink, s.feedback(ui, &r));
        let p = ui.painter();
        let paint = |p: &egui::Painter, color| {
            text(self.label)
                .size(s.t.font_size)
                .weight(s.m.weight)
                .width((area.width() - s.t.gap * 2.).max(0.))
                .color(color)
                .at(p, area.center(), Align2::CENTER_CENTER);
        };
        p.rect_filled(area, s.t.radius, fill);
        paint(p, s.t.ink);
        if let Some(start) = pending {
            if s.seconds > 0. {
                ui.ctx().request_repaint();
            } else {
                let elapsed = Duration::from_secs_f64((now - start).max(0.));
                ui.ctx()
                    .request_repaint_after(self.hold.saturating_sub(elapsed));
            }
        }
        if part > 0. && (s.seconds > 0. || part == 1.) {
            let mut filled = area;
            filled.set_right(area.left() + area.width() * part);
            let clipped = p.with_clip_rect(filled.intersect(p.clip_rect()));
            clipped.rect_filled(area, s.t.radius, s.t.accent);
            paint(&clipped, s.t.background);
        }
        focus(ui, &r, s.t.radius);
        r
    }
}

/// Drag a row to a new place or move it with the up/down arrows. The held row follows the
/// pointer and the others give way. Items change order on release, without cloning.
/// A label may change during a drag, for example to show progress. The gesture is cancelled
/// when another row takes the place of the held one or the number of rows changes. If new
/// records can replace the old ones, include the queue revision in the list key.
#[must_use]
pub struct ReorderList<'a, T> {
    key: Id,
    items: &'a mut [T],
    style: WidgetStyle,
}
impl<'a, T: AsRef<str>> ReorderList<'a, T> {
    pub fn new(key: impl Hash + Debug, items: &'a mut [T]) -> Self {
        Self {
            key: Id::unique(key),
            items,
            style: WidgetStyle::default(),
        }
    }
    pub fn style(mut self, style: WidgetStyle) -> Self {
        self.style = style;
        self
    }
}

/// The labels of the list in the last frame of a drag.
#[derive(Clone)]
struct Queue {
    row: Id,
    labels: Vec<Id>,
}
impl Queue {
    /// Rows are identified by position. A new label is an update of the same row,
    /// a label that belonged to another row means that the host has moved the rows.
    fn keeps_row(&self, next: &Self, held: usize) -> bool {
        let label = next.labels[held];
        self.row == next.row
            && self.labels.len() == next.labels.len()
            && (self.labels[held] == label || !self.labels.contains(&label))
    }
}

/// The row under the pointer and the place it would take if released now.
#[derive(Clone, Copy)]
struct Held {
    from: usize,
    to: usize,
    offset: f32,
}
impl Held {
    /// `step` is the distance between the tops of neighboring rows.
    fn track<T: AsRef<str>>(
        ui: &Ui,
        r: &Response,
        list: Rect,
        from: usize,
        items: &[T],
        step: f32,
    ) -> Option<Self> {
        let primary = PointerButton::Primary;
        // The primary pointer can hold only one row, even across multiple lists.
        let key = Id::unique("bitrix_ui.drag_order");
        if !ui.is_enabled() || !(r.is_pointer_button_down_on() || r.drag_stopped_by(primary)) {
            if r.clicked_by(primary) {
                ui.data_mut(|d| d.remove::<Queue>(key));
            }
            return None;
        }
        let queue = Queue {
            row: r.id,
            labels: items.iter().map(|i| Id::unique(i.as_ref())).collect(),
        };
        let pressed = ui.input(|i| i.pointer.primary_pressed());
        let is_same_row = ui.data_mut(|d| {
            let last = d.get_temp::<Queue>(key);
            let same = pressed || last.is_some_and(|last| last.keeps_row(&queue, from));
            if same && !r.drag_stopped() {
                d.insert_temp(key, queue);
            } else {
                d.remove::<Queue>(key);
            }
            same
        });
        if !is_same_row || !(r.dragged_by(primary) || r.drag_stopped_by(primary)) {
            return None;
        }
        let count = items.len();
        let (now, origin) = ui.input(|i| (i.pointer.interact_pos(), i.pointer.press_origin()));
        let now = now?;
        let to = (((now.y - list.top()) / step) as usize).min(count - 1);
        let steps = |place: usize| (place as f32 - from as f32) * step;
        // The origin is gone in the frame of release: the row lands in its new place.
        let offset = origin.map_or(steps(to), |origin| {
            (now.y - origin.y).clamp(steps(0), steps(count - 1))
        });
        Some(Self { from, to, offset })
    }

    /// Rows between the old and the new place give way by one step.
    fn shift(self, row: usize, step: f32) -> f32 {
        if (self.from + 1..=self.to).contains(&row) {
            -step
        } else if (self.to..self.from).contains(&row) {
            step
        } else {
            0.
        }
    }
}

/// Up and down arrows move the focused row by one place.
fn keyboard_move(ui: &Ui, r: &Response, row: usize, count: usize) -> Option<usize> {
    if !ui.is_enabled() || !r.has_focus() {
        return None;
    }
    let filter = egui::EventFilter {
        vertical_arrows: true,
        ..Default::default()
    };
    ui.memory_mut(|m| m.set_focus_lock_filter(r.id, filter));
    ui.input_mut(|input| {
        if input.consume_key(egui::Modifiers::NONE, Key::ArrowUp) {
            Some(row.saturating_sub(1))
        } else if input.consume_key(egui::Modifiers::NONE, Key::ArrowDown) {
            Some((row + 1).min(count - 1))
        } else {
            None
        }
    })
}

fn paint_row(ui: &Ui, s: Skin, r: &Response, row: Rect, label: &str) {
    let p = ui.painter();
    let fill = s.t.surface.lerp_to_gamma(s.t.ink, s.feedback(ui, r));
    p.rect_filled(row, s.t.radius, fill);
    let grip = row.left_center() + vec2(s.t.gap * 2., 0.);
    for dy in [-s.m.stroke, s.m.stroke] {
        p.hline(
            grip.x - s.t.gap / 2. ..=grip.x + s.t.gap / 2.,
            grip.y + dy,
            egui::Stroke::new(s.m.stroke, s.t.muted),
        );
    }
    text(label)
        .size(s.t.font_size)
        .color(s.t.ink)
        .width((row.width() - s.t.gap * 5.).max(0.))
        .at(p, grip + vec2(s.t.gap * 2., 0.), Align2::LEFT_CENTER);
    focus_rect(ui, r, row, s.t.radius);
}

impl<T: AsRef<str>> Widget for ReorderList<'_, T> {
    fn ui(self, ui: &mut Ui) -> Response {
        let s = self.style.resolve(ui);
        let id = ui.make_persistent_id(("reorder", self.key));
        let count = self.items.len();
        let height = s.height.unwrap_or(s.t.height).max(1.);
        let step = height + s.t.gap;
        let area = reserve(ui, s.width, count as f32 * step - s.t.gap);
        let place = |i: usize| {
            let top = area.min + vec2(0., i as f32 * step);
            Rect::from_min_size(top, vec2(area.width(), height))
        };
        let mut group = ui.interact(area, id, Sense::hover());
        let mut movement = None;
        let mut held = None;
        let mut rows = Vec::with_capacity(count);
        for (i, item) in self.items.iter().enumerate() {
            let r = drag(ui, place(i), id.with(i)).on_hover_cursor(CursorIcon::Grab);
            r.widget_info(|| WidgetInfo::labeled(Role::Button, ui.is_enabled(), item.as_ref()));
            if let Some(to) = keyboard_move(ui, &r, i, count) {
                movement = Some((i, to));
            }
            if let Some(row) = Held::track(ui, &r, area, i, self.items, step) {
                if r.drag_stopped() {
                    movement = Some((i, row.to));
                }
                ui.ctx().set_cursor_icon(CursorIcon::Grabbing);
                held = Some(row);
            }
            rows.push(r);
        }
        // Once released, items already stand in their new places, so nothing slides back.
        let seconds = if held.is_some() { s.seconds } else { 0. };
        for (i, (item, r)) in self.items.iter().zip(&rows).enumerate() {
            let shift = held.map_or(0., |h| h.shift(i, step));
            let y = s.ease.animate(ui.ctx(), r.id.with("shift"), shift, seconds);
            if held.is_none_or(|h| h.from != i) {
                paint_row(ui, s, r, place(i).translate(vec2(0., y)), item.as_ref());
            }
        }
        if let Some(Held { from, offset, .. }) = held {
            let row = place(from).translate(vec2(0., offset));
            paint_row(ui, s, &rows[from], row, self.items[from].as_ref());
        }
        if let Some((from, to)) = movement
            && from != to
        {
            if from < to {
                self.items[from..=to].rotate_left(1);
            } else {
                self.items[to..=from].rotate_right(1);
            }
            ui.memory_mut(|m| m.request_focus(id.with(to)));
            group.mark_changed();
        }
        if rows.iter().any(Response::drag_stopped) || group.changed() {
            ui.ctx().request_repaint();
        }
        rows.into_iter().fold(group, |group, r| group.union(r))
    }
}
