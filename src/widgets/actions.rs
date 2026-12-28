use super::{WidgetStyle, reserve, visual::drag};
use crate::{focus, fraction, text};
use egui::{Align2, Id, Key, Rect, Response, Role, Sense, Ui, Widget, WidgetInfo, vec2};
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
        let pointer = r.is_pointer_button_down_on();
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

/// Move rows on drop or with the up/down arrows. No cloning of application items.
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
impl<T: AsRef<str>> Widget for ReorderList<'_, T> {
    fn ui(self, ui: &mut Ui) -> Response {
        let s = self.style.resolve(ui);
        let id = ui.make_persistent_id(("reorder", self.key));
        let count = self.items.len();
        let height = s.height.unwrap_or(s.t.height).max(1.);
        let stride = height + s.t.gap;
        let area = reserve(ui, s.width, count as f32 * stride - s.t.gap);
        let mut group = ui.interact(area, id, Sense::hover());
        let mut movement = None;
        for (i, item) in self.items.iter().enumerate() {
            let row = Rect::from_min_size(
                area.min + vec2(0., i as f32 * stride),
                vec2(area.width(), height),
            );
            let r = drag(ui, row, id.with(i)).on_hover_cursor(egui::CursorIcon::Grab);
            r.widget_info(|| WidgetInfo::labeled(Role::Button, ui.is_enabled(), item.as_ref()));
            if ui.is_enabled() && r.has_focus() {
                ui.memory_mut(|m| {
                    m.set_focus_lock_filter(
                        r.id,
                        egui::EventFilter {
                            vertical_arrows: true,
                            ..Default::default()
                        },
                    )
                });
                let next = ui.input_mut(|input| {
                    if input.consume_key(egui::Modifiers::NONE, Key::ArrowUp) {
                        Some(i.saturating_sub(1))
                    } else if input.consume_key(egui::Modifiers::NONE, Key::ArrowDown) {
                        Some((i + 1).min(count - 1))
                    } else {
                        None
                    }
                });
                if let Some(to) = next {
                    movement = Some((i, to));
                }
            }
            if ui.is_enabled()
                && (r.dragged() || r.drag_stopped())
                && let Some(pos) = ui.input(|input| input.pointer.interact_pos())
            {
                let to = (((pos.y - area.top()) / stride) as usize).min(count - 1);
                if r.drag_stopped() {
                    movement = Some((i, to));
                } else {
                    ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
                    let y = area.top() + to as f32 * stride + if to > i { height } else { 0. };
                    ui.painter().hline(
                        area.x_range(),
                        y,
                        egui::Stroke::new(s.m.stroke, s.t.accent),
                    );
                }
            }
            let fill = s.t.surface.lerp_to_gamma(s.t.ink, s.feedback(ui, &r));
            let p = ui.painter();
            p.rect_filled(row, s.t.radius, fill);
            let grip = row.left_center() + vec2(s.t.gap * 2., 0.);
            for dy in [-s.m.stroke, s.m.stroke] {
                p.hline(
                    grip.x - s.t.gap / 2. ..=grip.x + s.t.gap / 2.,
                    grip.y + dy,
                    egui::Stroke::new(s.m.stroke, s.t.muted),
                );
            }
            text(item.as_ref())
                .size(s.t.font_size)
                .color(s.t.ink)
                .width((area.width() - s.t.gap * 5.).max(0.))
                .at(p, grip + vec2(s.t.gap * 2., 0.), Align2::LEFT_CENTER);
            focus(ui, &r, s.t.radius);
            group = group.union(r);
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
            ui.ctx().request_repaint();
        }
        group
    }
}
