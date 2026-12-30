use super::{
    WidgetStyle,
    visual::{adjust, arc, drag, pointer, track},
};
use crate::{focus, fraction};
use egui::{Id, Rect, Response, Stroke, Ui, Vec2, Widget, WidgetInfo, pos2, vec2};
use std::{
    f32::consts::{FRAC_PI_2, FRAC_PI_4, PI, TAU},
    fmt::Debug,
    hash::Hash,
    ops::RangeInclusive,
};

/// A dial with a quarter-turn dead zone centered at six o'clock.
#[must_use]
pub struct Knob<'a> {
    key: Id,
    value: &'a mut f32,
    range: RangeInclusive<f32>,
    label: &'a str,
    style: WidgetStyle,
}
impl<'a> Knob<'a> {
    pub fn new(key: impl Hash + Debug, value: &'a mut f32, range: RangeInclusive<f32>) -> Self {
        Self {
            key: Id::unique(key),
            value,
            range,
            label: "Значение",
            style: WidgetStyle::default(),
        }
    }
    /// Accessible name, supplied by the host in the interface language.
    pub fn label(mut self, label: &'a str) -> Self {
        self.label = label;
        self
    }
    pub fn style(mut self, style: WidgetStyle) -> Self {
        self.style = style;
        self
    }
}

const SWEEP: f32 = PI + FRAC_PI_2;
const START: f32 = -FRAC_PI_2 - SWEEP / 2.;
fn knob_part(delta: Vec2) -> f32 {
    let angle = delta.angle();
    let angle = if angle > FRAC_PI_2 {
        angle - TAU
    } else {
        angle
    };
    fraction((angle - START) / SWEEP)
}

/// Follow the pointer by the shortest turn. The result is not limited to the range, so a drag
/// past either end waits there instead of jumping across the dead zone to the other one.
fn unwind(turn: f32, delta: Vec2) -> f32 {
    let gap = delta.angle() - START - turn * SWEEP;
    turn + (gap - TAU * (gap / TAU).round()) / SWEEP
}

fn drag_part(ui: &Ui, r: &Response, delta: Vec2) -> f32 {
    let id = r.id.with("turn");
    let turn = ui.data_mut(|d| {
        let turn = d.get_temp_mut_or_insert_with(id, || knob_part(delta));
        *turn = unwind(*turn, delta);
        *turn
    });
    fraction(turn)
}

impl Widget for Knob<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let s = self.style.resolve(ui);
        let id = ui.make_persistent_id(("knob", self.key));
        let area = s.square(ui);
        let mut r = drag(ui, area, id);
        let (lo, hi) = self.range.into_inner();
        let span = hi - lo;
        let active = ui.is_enabled() && span.is_finite() && span != 0.;
        let mut part = fraction((*self.value - lo) / span);
        if active {
            let turned = pointer(ui, &r)
                .map(|pos| pos - area.center())
                .filter(|v| v.length() > s.m.stroke)
                .map(|delta| drag_part(ui, &r, delta));
            if !r.is_pointer_button_down_on() {
                ui.data_mut(|d| d.remove::<f32>(r.id.with("turn")));
            }
            if let Some(next) = turned.or_else(|| adjust(ui, &r, part)) {
                part = next;
                let value = egui::lerp(lo..=hi, part);
                if value != *self.value {
                    *self.value = value;
                    r.mark_changed();
                }
            }
        }
        r.widget_info(|| WidgetInfo::slider(active, *self.value as f64, self.label));
        if ui.is_rect_visible(area) && area.is_positive() {
            let mut live = s;
            if r.is_pointer_button_down_on() {
                live.seconds = 0.;
            }
            let angle = START + live.animate(ui, id, part) * SWEEP;
            let center = area.center();
            let radius = area.width() / 2.;
            let stroke = s.m.track.min(radius / 2.);
            let inner = (radius - stroke - s.t.gap / 2.).max(0.);
            let accent = if active { s.t.accent } else { s.t.muted };
            let fill = s.t.surface.lerp_to_gamma(s.t.ink, s.feedback(ui, &r));
            ui.painter().circle_filled(center, inner, fill);
            arc(ui, area, START..=FRAC_PI_4, Stroke::new(stroke, s.t.border));
            arc(ui, area, START..=angle, Stroke::new(stroke, accent));
            let marker = Vec2::angled(angle) * (inner - s.t.gap / 2.).max(0.);
            ui.painter().line_segment(
                [center + marker / 2., center + marker],
                Stroke::new(s.m.stroke, accent),
            );
            focus(ui, &r, s.t.radius);
        }
        r
    }
}

/// Ordered endpoints in an ascending domain. Each thumb is independently focusable.
#[must_use]
pub struct RangeSlider<'a> {
    key: Id,
    values: &'a mut [f32; 2],
    range: RangeInclusive<f32>,
    labels: [&'a str; 2],
    style: WidgetStyle,
}
impl<'a> RangeSlider<'a> {
    pub fn new(
        key: impl Hash + Debug,
        values: &'a mut [f32; 2],
        range: RangeInclusive<f32>,
    ) -> Self {
        Self {
            key: Id::unique(key),
            values,
            range,
            labels: ["Начало", "Конец"],
            style: WidgetStyle::default(),
        }
    }
    /// Accessible names of the two thumbs, supplied by the host in the interface language.
    pub fn labels(mut self, min: &'a str, max: &'a str) -> Self {
        self.labels = [min, max];
        self
    }
    pub fn style(mut self, style: WidgetStyle) -> Self {
        self.style = style;
        self
    }
}
impl Widget for RangeSlider<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let s = self.style.resolve(ui);
        let area = s.area(ui, s.t.height);
        let id = ui.make_persistent_id(("range", self.key));
        let mut group = ui.interact(area, id, egui::Sense::hover());
        if !area.is_positive() {
            return group;
        }
        let (lo, hi) = self.range.into_inner();
        let span = hi - lo;
        let active = ui.is_enabled() && span.is_finite() && span > 0.;
        let radius = s.m.thumb.min(area.height() / 2.).min(area.width() / 4.);
        let rail = area.shrink2(vec2(radius, 0.));
        let x = |part: f32| rail.left() + part * rail.width();
        let mut parts = self.values.map(|v| fraction((v - lo) / span));
        parts[0] = parts[0].min(parts[1]);
        let middle = x((parts[0] + parts[1]) / 2.);
        let mut left = area;
        left.set_right(middle);
        let mut right = area;
        right.set_left(middle);
        let mut handles = [drag(ui, left, id.with(0)), drag(ui, right, id.with(1))];
        for (i, r) in handles.iter_mut().enumerate() {
            if active {
                let target = pointer(ui, r)
                    .map(|p| fraction((p.x - rail.left()) / rail.width()))
                    .or_else(|| adjust(ui, r, parts[i]));
                if let Some(next) = target {
                    parts[i] = if i == 0 {
                        next.min(parts[1])
                    } else {
                        next.max(parts[0])
                    };
                    let value = egui::lerp(lo..=hi, parts[i]);
                    if value != self.values[i] {
                        self.values[i] = value;
                        group.mark_changed();
                    }
                }
            }
            r.widget_info(|| WidgetInfo::slider(active, self.values[i] as f64, self.labels[i]));
        }
        let mut live = s;
        if handles.iter().any(Response::is_pointer_button_down_on) {
            live.seconds = 0.;
        }
        let centers = [0, 1].map(|i| {
            pos2(
                x(live.animate(ui, handles[i].id, parts[i])),
                rail.center().y,
            )
        });
        track(ui, rail, 1., s.m.track, s.t.border);
        let accent = if active { s.t.accent } else { s.t.muted };
        track(
            ui,
            Rect::from_two_pos(centers[0] - vec2(0., radius), centers[1] + vec2(0., radius)),
            1.,
            s.m.track,
            accent,
        );
        for (r, center) in handles.into_iter().zip(centers) {
            let size = radius * (1. + s.feedback(ui, &r));
            ui.painter().circle(
                center,
                size,
                accent,
                Stroke::new(s.m.stroke, s.t.background),
            );
            crate::paint::focus_rect(
                ui,
                &r,
                Rect::from_center_size(center, Vec2::splat(size * 2.)),
                s.t.radius,
            );
            group = group.union(r);
        }
        group
    }
}
