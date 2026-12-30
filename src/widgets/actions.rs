use super::{
    WidgetStyle, reserve,
    visual::{Skin, drag},
};
use crate::{focus, fraction, paint::focus_rect, text};
use egui::{
    Align2, CursorIcon, Id, Key, Rect, Response, Role, Sense, Ui, Widget, WidgetInfo, vec2,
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
#[derive(Clone, Copy, Default)]
struct Hold {
    start: Option<f64>,
    fired: bool,
    cancelled: bool,
}

impl Hold {
    fn update(&mut self, down: bool, inside: bool, now: f64, seconds: f64) -> (f32, bool) {
        if !down {
            *self = Self::default();
            return (0., false);
        }
        self.cancelled |= !inside;
        if self.cancelled {
            return (0., false);
        }
        let elapsed = now - *self.start.get_or_insert(now);
        let complete = elapsed >= seconds;
        let trigger = complete && !self.fired;
        self.fired |= complete;
        let part = if complete {
            1.
        } else {
            fraction((elapsed / seconds) as f32)
        };
        (part, trigger)
    }
}

impl Widget for HoldButton<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let s = self.style.resolve(ui);
        let area = s.area(ui, s.t.height);
        let id = ui.make_persistent_id(("hold", self.key));
        let mut r = drag(ui, area, id);
        // Confirmation is often destructive, so a context click must not count.
        let pointer = r.is_pointer_button_down_on() && ui.input(|i| i.pointer.primary_down());
        let keyboard =
            r.has_focus() && ui.input(|i| i.key_down(Key::Space) || i.key_down(Key::Enter));
        let inside = keyboard || r.contains_pointer();
        let down = ui.is_enabled() && ui.input(|i| i.focused) && (pointer || keyboard);
        let now = ui.input(|i| i.time);
        let (part, fired, pending) = ui.data_mut(|d| {
            let state = d.get_temp_mut_or_default::<Hold>(id);
            let (part, fired) = state.update(down, inside, now, self.hold.as_secs_f64());
            (
                part,
                fired,
                state.start.filter(|_| !state.cancelled && !state.fired),
            )
        });
        if fired {
            r.mark_changed();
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

/// The row under the pointer and the place it would take if released now.
#[derive(Clone, Copy)]
struct Held {
    from: usize,
    to: usize,
    offset: f32,
}
impl Held {
    /// `step` is the distance between the tops of neighboring rows.
    fn track(
        ui: &Ui,
        r: &Response,
        list: Rect,
        from: usize,
        count: usize,
        step: f32,
    ) -> Option<Self> {
        let primary = egui::PointerButton::Primary;
        if !ui.is_enabled() || !(r.dragged_by(primary) || r.drag_stopped_by(primary)) {
            return None;
        }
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
            if let Some(row) = Held::track(ui, &r, area, i, count, step) {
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
