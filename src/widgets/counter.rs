use super::WidgetStyle;
use crate::text;
use egui::{Align2, Id, Rect, Response, Role, Sense, Ui, Widget, WidgetInfo, vec2};
use std::{fmt::Debug, hash::Hash};

/// Only changed places roll. Integer storage preserves the units of large counters.
#[must_use]
pub struct AnimatedCounter {
    key: Id,
    value: u64,
    style: WidgetStyle,
}
impl AnimatedCounter {
    pub fn new(key: impl Hash + Debug, value: u64) -> Self {
        Self {
            key: Id::unique(key),
            value,
            style: WidgetStyle::default(),
        }
    }
    pub fn style(mut self, style: WidgetStyle) -> Self {
        self.style = style;
        self
    }
}
#[derive(Clone, Copy)]
struct Roll {
    from: u64,
    to: u64,
    start: f64,
}
impl Widget for AnimatedCounter {
    fn ui(self, ui: &mut Ui) -> Response {
        let s = self.style.resolve(ui);
        let id = ui.make_persistent_id(("counter", self.key));
        let size = s.m.counter_size;
        let area = s.area(ui, size + s.t.gap);
        let r = ui.interact(area, id, Sense::hover());
        r.widget_info(|| WidgetInfo::labeled(Role::Label, ui.is_enabled(), self.value));
        if !ui.is_rect_visible(area) {
            return r;
        }
        let now = ui.input(|i| i.time);
        let value = self.value;
        let roll = ui.data_mut(|d| {
            let state = d.get_temp_mut_or_insert_with(id, || Roll {
                from: value,
                to: value,
                start: now,
            });
            if state.to != value {
                *state = Roll {
                    from: state.to,
                    to: value,
                    start: now,
                };
            }
            *state
        });
        let part = if roll.from == roll.to {
            1.
        } else {
            s.phase(ui, now - roll.start)
        };
        let direction = if value >= roll.from { 1. } else { -1. };
        let old = roll.from.to_string();
        let new = value.to_string();
        let p = ui.painter().with_clip_rect(area.intersect(ui.clip_rect()));
        let mut columns = old.len().max(new.len());
        if part == 1. {
            columns = new.len();
        }
        let advance = (size * crate::theme::DIGIT_ADVANCE).min(area.width() / columns as f32);
        // The units slide along with the first digit instead of jumping by a whole column.
        let places = egui::lerp(old.len() as f32..=new.len() as f32, part);
        let first = area.left_center() + vec2(advance * (places - 0.5), 0.);
        for i in 0..columns {
            let center = first - vec2(i as f32 * advance, 0.);
            let slot = Rect::from_center_size(center, vec2(advance, area.height()));
            let paint = |digit: &str, y: f32| {
                text(digit)
                    .size(size.min(advance / crate::theme::DIGIT_ADVANCE))
                    .weight(s.m.weight)
                    .color(s.t.ink)
                    .at(
                        &p.with_clip_rect(slot.intersect(p.clip_rect())),
                        center + vec2(0., y * area.height() * direction),
                        Align2::CENTER_CENTER,
                    );
            };
            let a = digit(&old, i);
            let b = digit(&new, i);
            if a == b || part == 1. {
                paint(b, 0.);
            } else {
                paint(a, -part);
                paint(b, 1. - part);
            }
        }
        r
    }
}

fn digit(value: &str, place: usize) -> &str {
    // Decimal formatting of u64 produces ASCII, so byte and digit offsets agree.
    let end = value.len().saturating_sub(place);
    &value[end.saturating_sub(1)..end]
}
