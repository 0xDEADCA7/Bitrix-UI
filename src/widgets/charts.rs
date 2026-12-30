use super::{
    WidgetStyle, reserve,
    visual::{arc, reading},
};
use crate::{fraction, text};
use egui::{
    Align2, Color32, Id, Rect, Response, Role, Sense, Stroke, StrokeKind, Ui, Widget, WidgetInfo,
    pos2, vec2,
};
use std::{
    f32::consts::{FRAC_PI_2, TAU},
    fmt::Debug,
    hash::Hash,
};

/// Levels of the default palette, from an empty cell to the accent color.
const LEVELS: usize = 5;
/// Columns that fade in together while the grid appears from left to right.
const AT_ONCE: f32 = 6.;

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
    label: &'a str,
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
            label: "",
            style: WidgetStyle::default(),
        }
    }
    /// Side of a square cell. Defaults to `Metrics::cell`.
    pub fn cell_size(mut self, cell: f32) -> Self {
        self.cell = Some(cell);
        self
    }
    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = Some(gap);
        self
    }
    /// One color per level starting from zero. Higher levels use the last color.
    pub fn colors(mut self, colors: &'a [Color32]) -> Self {
        self.colors = colors;
        self
    }
    /// Tooltips in the order of the values.
    pub fn labels(mut self, labels: &'a [&'a str]) -> Self {
        self.labels = labels;
        self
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
        r.widget_info(|| WidgetInfo::labeled(Role::Image, ui.is_enabled(), self.label));
        if !ui.is_rect_visible(area) || !area.is_positive() {
            return r;
        }
        let default: [Color32; LEVELS] = std::array::from_fn(|i| {
            let part = i as f32 / (LEVELS - 1) as f32;
            s.t.surface.lerp_to_gamma(s.t.accent, part)
        });
        let colors = if self.colors.is_empty() {
            &default
        } else {
            self.colors
        };
        let top = colors.len() - 1;
        let front = s.reveal(ui, id) * (self.cols as f32 + AT_ONCE);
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
            let reveal = fraction((front - col as f32) / AT_ONCE);
            for row in rows.clone() {
                let index = col.saturating_mul(self.rows).saturating_add(row);
                let level = self.values.get(index).copied().unwrap_or_default();
                let shade = s.animate(ui, id.with(index), level.min(top) as f32);
                // The palette may have become shorter while the shade was fading.
                let low = (shade as usize).min(top);
                let color = colors[low].lerp_to_gamma(colors[(low + 1).min(top)], shade.fract());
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

/// A compact trend scaled to its own minimum and maximum. The line draws itself once.
#[must_use]
pub struct Sparkline<'a> {
    key: Id,
    values: &'a [f32],
    label: &'a str,
    style: WidgetStyle,
}
impl<'a> Sparkline<'a> {
    pub fn new(key: impl Hash + Debug, values: &'a [f32]) -> Self {
        Self {
            key: Id::unique(key),
            values,
            label: "",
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
impl Widget for Sparkline<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let s = self.style.resolve(ui);
        let area = s.area(ui, s.t.height);
        let id = ui.make_persistent_id(("spark", self.key));
        let r = ui.interact(area, id, Sense::hover());
        r.widget_info(|| WidgetInfo::labeled(Role::Image, ui.is_enabled(), self.label));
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

/// Two rates over the same recent moments: bars for the main one, a line for the other.
/// Both share one scale from zero, new values come from the right.
#[must_use]
pub struct RateChart<'a> {
    key: Id,
    bars: &'a [f32],
    line: &'a [f32],
    slots: usize,
    label: &'a str,
    style: WidgetStyle,
}
impl<'a> RateChart<'a> {
    const SLOTS: usize = 60;

    pub fn new(key: impl Hash + Debug, bars: &'a [f32]) -> Self {
        Self {
            key: Id::unique(key),
            bars,
            line: &[],
            slots: Self::SLOTS,
            label: "Скорость",
            style: WidgetStyle::default(),
        }
    }
    pub fn line(mut self, line: &'a [f32]) -> Self {
        self.line = line;
        self
    }
    /// How many moments fit in the chart. A narrow chart shows fewer.
    pub fn slots(mut self, slots: usize) -> Self {
        self.slots = slots;
        self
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
impl<'a> Widget for RateChart<'a> {
    fn ui(self, ui: &mut Ui) -> Response {
        let s = self.style.resolve(ui);
        let area = s.area(ui, s.m.chart);
        let id = ui.make_persistent_id(("rate", self.key));
        let r = ui.interact(area, id, Sense::hover());
        r.widget_info(|| WidgetInfo::labeled(Role::Image, ui.is_enabled(), self.label));
        if !ui.is_rect_visible(area) || !area.is_positive() {
            return r;
        }
        let gap = s.m.bar_gap.max(0.);
        let fit = ((area.width() + gap) / (s.m.bar.max(1.) + gap)) as usize;
        let slots = self.slots.min(fit).max(1);
        let stride = (area.width() + gap) / slots as f32;
        let width = (stride - gap).max(1.);

        let recent = |values: &'a [f32]| &values[values.len().saturating_sub(slots)..];
        let (bars, line) = (recent(self.bars), recent(self.line));
        let valid = |v: f32| if v.is_finite() { v.max(0.) } else { 0. };
        let top = bars
            .iter()
            .chain(line)
            .copied()
            .map(valid)
            .fold(0., f32::max);
        let top = s.animate(ui, id.with("top"), top).max(f32::MIN_POSITIVE);

        // Room for the line and its dot at the very top.
        let floor = s.m.bar.min(area.height());
        let room = (area.height() - floor - s.m.stroke).max(0.);
        let height = |v: f32| floor + fraction(valid(v) / top) * room;
        let left = |slot: usize| area.left() + slot as f32 * stride;
        for slot in 0..slots {
            // Moments before the first value stay as empty marks.
            let value = (slot + bars.len())
                .checked_sub(slots)
                .map(|index| bars[index]);
            let (h, color) = value.map_or((floor, s.t.border), |v| (height(v), s.t.accent));
            let corner = pos2(left(slot), area.bottom() - h);
            let bar = Rect::from_min_size(corner, vec2(width, h));
            ui.painter().rect_filled(bar, s.m.cell_radius, color);
        }
        let first = slots - line.len();
        let points: Vec<_> = line
            .iter()
            .enumerate()
            .map(|(i, &v)| pos2(left(first + i) + width / 2., area.bottom() - height(v)))
            .collect();
        if let Some(&end) = points.last() {
            let stroke = Stroke::new(s.m.stroke, s.t.muted);
            ui.painter().line(points, stroke);
            ui.painter().circle_filled(end, s.m.stroke, s.t.muted);
        }
        r
    }
}

/// A share of a whole from zero to one with a percentage in the center.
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
        let goal = fraction(self.part);
        r.widget_info(|| reading(ui, Role::ProgressIndicator, goal));
        if ui.is_rect_visible(area) && area.is_positive() {
            let part = s.animate(ui, id, goal);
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
