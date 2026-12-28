use super::{WidgetStyle, reserve, visual::arc};
use crate::{fraction, text};
use egui::{
    Align2, Color32, Id, Rect, Response, Sense, Stroke, StrokeKind, Ui, Widget, pos2, vec2,
};
use std::{
    f32::consts::{FRAC_PI_2, TAU},
    fmt::Debug,
    hash::Hash,
};

/// Column-major levels. Missing cells use level zero, excess data is ignored.
#[must_use]
pub struct ActivityGrid<'a> {
    key: Id,
    values: &'a [usize],
    rows: usize,
    cols: usize,
    cell: Option<f32>,
    gap: Option<f32>,
    colors: &'a [Color32],
    labels: &'a [&'a str],
    style: WidgetStyle,
}
impl<'a> ActivityGrid<'a> {
    pub fn new(key: impl Hash + Debug, values: &'a [usize], rows: usize, cols: usize) -> Self {
        Self {
            key: Id::unique(key),
            values,
            rows,
            cols,
            cell: None,
            gap: None,
            colors: &[],
            labels: &[],
            style: WidgetStyle::default(),
        }
    }
    pub fn cell_size(mut self, cell: f32) -> Self {
        self.cell = Some(cell);
        self
    }
    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = Some(gap);
        self
    }
    pub fn colors(mut self, colors: &'a [Color32]) -> Self {
        self.colors = colors;
        self
    }
    pub fn labels(mut self, labels: &'a [&'a str]) -> Self {
        self.labels = labels;
        self
    }
    pub fn style(mut self, style: WidgetStyle) -> Self {
        self.style = style;
        self
    }
}
impl Widget for ActivityGrid<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let s = self.style.resolve(ui);
        let id = ui.make_persistent_id(("activity", self.key));
        let gap = self.gap.unwrap_or(s.m.cell_gap).max(0.);
        let cell = self.cell.unwrap_or(s.m.cell).max(1.);
        let pitch = gap + cell;
        let extent = |n: usize| (n as f32 * pitch - gap).max(0.);
        let area = reserve(ui, Some(extent(self.cols)), extent(self.rows));
        let r = ui.interact(area, id, Sense::hover());
        if !ui.is_rect_visible(area) || !area.is_positive() {
            return r;
        }
        let reveal = s.reveal(ui, id);
        let clip = area.intersect(ui.clip_rect());
        let p = ui.painter().with_clip_rect(clip);
        let range = |start: f32, end: f32, n: usize| {
            (start / pitch).floor() as usize..n.min((end / pitch).ceil() as usize)
        };
        let columns = range(
            clip.left() - area.left(),
            clip.right() - area.left(),
            self.cols,
        );
        let rows = range(
            clip.top() - area.top(),
            clip.bottom() - area.top(),
            self.rows,
        );
        let pointer = ui.input(|i| i.pointer.hover_pos());
        let mut hovered = None;
        for col in columns {
            for row in rows.clone() {
                let index = col.saturating_mul(self.rows).saturating_add(row);
                let level = self.values.get(index).copied().unwrap_or_default();
                let color = if self.colors.is_empty() {
                    const MAX_LEVEL: usize = 4;
                    s.t.surface
                        .lerp_to_gamma(s.t.accent, level.min(MAX_LEVEL) as f32 / MAX_LEVEL as f32)
                } else {
                    self.colors[level.min(self.colors.len() - 1)]
                };
                let offset = vec2(col as f32, row as f32) * pitch;
                let square = Rect::from_min_size(area.min + offset, vec2(cell, cell));
                p.rect_filled(
                    square,
                    s.m.cell_radius,
                    s.t.background.lerp_to_gamma(color, reveal),
                );
                if r.hovered() && pointer.is_some_and(|p| square.contains(p)) {
                    p.rect_stroke(
                        square,
                        s.m.cell_radius,
                        Stroke::new(s.m.stroke, s.t.ink),
                        StrokeKind::Inside,
                    );
                    hovered = Some((index, level));
                }
            }
        }
        if let Some((index, level)) = hovered {
            if let Some(label) = self.labels.get(index) {
                r.on_hover_text(*label)
            } else {
                r.on_hover_text(format!("{} · {level}", index + 1))
            }
        } else {
            r
        }
    }
}

#[must_use]
pub struct Sparkline<'a> {
    key: Id,
    values: &'a [f32],
    style: WidgetStyle,
}
impl<'a> Sparkline<'a> {
    pub fn new(key: impl Hash + Debug, values: &'a [f32]) -> Self {
        Self {
            key: Id::unique(key),
            values,
            style: WidgetStyle::default(),
        }
    }
    pub fn style(mut self, style: WidgetStyle) -> Self {
        self.style = style;
        self
    }
}
impl Widget for Sparkline<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let s = self.style.resolve(ui);
        let area = s.area(ui, s.t.height);
        let id = ui.make_persistent_id(("spark", self.key));
        let r = ui.interact(area, id, Sense::hover());
        let bounds = area.shrink(s.m.stroke);
        if !ui.is_rect_visible(bounds) || !bounds.is_positive() || self.values.is_empty() {
            return r;
        }
        let valid = |v: &f32| if v.is_finite() { *v as f64 } else { 0. };
        let (lo, hi) = self
            .values
            .iter()
            .map(valid)
            .fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), v| {
                (lo.min(v), hi.max(v))
            });
        let last = self.values.len() - 1;
        let point = |i: usize| {
            let part = if hi > lo {
                ((valid(&self.values[i]) - lo) / (hi - lo)) as f32
            } else {
                0.5
            };
            let x = if last == 0 {
                0.5
            } else {
                i as f32 / last as f32
            };
            pos2(
                bounds.left() + x * bounds.width(),
                bounds.bottom() - part * bounds.height(),
            )
        };
        let front = s.reveal(ui, id) * last as f32;
        let at = (front as usize).min(last);
        let mut points: Vec<_> = (0..=at).map(point).collect();
        if at < last {
            points.push(point(at).lerp(point(at + 1), front.fract()));
        }
        let end = points[points.len() - 1];
        ui.painter()
            .line(points, Stroke::new(s.m.stroke, s.t.accent));
        ui.painter().circle_filled(end, s.m.stroke, s.t.accent);
        r
    }
}

#[must_use]
pub struct RingProgress {
    key: Id,
    part: f32,
    style: WidgetStyle,
}
impl RingProgress {
    pub fn new(key: impl Hash + Debug, part: f32) -> Self {
        Self {
            key: Id::unique(key),
            part,
            style: WidgetStyle::default(),
        }
    }
    pub fn style(mut self, style: WidgetStyle) -> Self {
        self.style = style;
        self
    }
}
impl Widget for RingProgress {
    fn ui(self, ui: &mut Ui) -> Response {
        let s = self.style.resolve(ui);
        let area = s.square(ui);
        let id = ui.make_persistent_id(("ring", self.key));
        let r = ui.interact(area, id, Sense::hover());
        if ui.is_rect_visible(area) && area.is_positive() {
            let part = s.animate(ui, id, fraction(self.part));
            let stroke = s.m.track.min(area.width() / 2.);
            ui.painter().circle_stroke(
                area.center(),
                (area.width() - stroke) / 2.,
                Stroke::new(stroke, s.t.border),
            );
            arc(
                ui,
                area,
                -FRAC_PI_2..=TAU * part - FRAC_PI_2,
                Stroke::new(stroke, s.t.accent),
            );
            text(&format!("{:.0}%", part * 100.))
                .weight(s.m.weight)
                .size(s.t.font_size)
                .width(area.width() - stroke * 2.)
                .color(s.t.ink)
                .at(ui.painter(), area.center(), Align2::CENTER_CENTER);
        }
        r
    }
}
