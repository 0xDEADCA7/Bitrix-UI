use super::visual::{Skin, WidgetStyle, adjust, drag, pointer, reading, track};
use crate::{focus, fraction};
use egui::{Id, Rect, Response, Role, Sense, Ui, Widget, WidgetInfo, pos2, vec2};
use std::{fmt::Debug, hash::Hash, time::Duration};

/// Signed amplitudes and a normalized playhead, both owned by the application.
#[must_use]
pub struct Waveform<'a> {
    key: Id,
    samples: &'a [f32],
    progress: &'a mut f32,
    label: &'a str,
    style: WidgetStyle,
}
impl<'a> Waveform<'a> {
    pub fn new(key: impl Hash + Debug, samples: &'a [f32], progress: &'a mut f32) -> Self {
        Self {
            key: Id::unique(key),
            samples,
            progress,
            label: "Track",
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
impl Widget for Waveform<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let s = self.style.resolve(ui);
        let area = s.area(ui, s.m.chart);
        let id = ui.make_persistent_id(("waveform", self.key));
        let mut r = drag(ui, area, id);
        if !area.is_positive() || !ui.is_rect_visible(area) {
            return r;
        }
        let seek = pointer(ui, &r).map(|p| fraction((p.x - area.left()) / area.width()));
        if ui.is_enabled()
            && let Some(part) = seek.or_else(|| adjust(ui, &r, *self.progress))
            && part != *self.progress
        {
            *self.progress = part;
            r.mark_changed();
        }
        let goal = fraction(*self.progress);
        r.widget_info(|| WidgetInfo::slider(ui.is_enabled(), goal as f64, self.label));
        let mut live = s;
        if seek.is_some() {
            live.seconds = 0.;
        }
        let played = live.animate(ui, id, goal);
        let hover = s.feedback(ui, &r);
        let idle = s.t.border.lerp_to_gamma(s.t.ink, hover);
        // Short recordings repeat samples, so the track is always made of thin sticks.
        let sticks = capacity(area, s);
        bars(area, s, self.samples, sticks, |_, rect, level| {
            let h = (level * rect.height()).max(rect.width()).min(rect.height());
            let bar = Rect::from_center_size(rect.center(), vec2(rect.width(), h));
            let x = (bar.center().x - area.left()) / area.width();
            let color = if x <= played { s.t.accent } else { idle };
            ui.painter().rect_filled(bar, s.m.cell_radius, color);
        });
        focus(ui, &r, s.t.radius);
        r
    }
}

/// A frequency band per level. Dense input is reduced by peak, never by dropping the tail.
#[must_use]
pub struct Spectrum<'a> {
    key: Id,
    levels: &'a [f32],
    label: &'a str,
    style: WidgetStyle,
}
impl<'a> Spectrum<'a> {
    pub fn new(key: impl Hash + Debug, levels: &'a [f32]) -> Self {
        Self {
            key: Id::unique(key),
            levels,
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
impl Widget for Spectrum<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let s = self.style.resolve(ui);
        let area = s.area(ui, s.m.chart);
        let id = ui.make_persistent_id(("spectrum", self.key));
        let r = ui.interact(area, id, Sense::hover());
        r.widget_info(|| WidgetInfo::labeled(Role::Image, ui.is_enabled(), self.label));
        if ui.is_rect_visible(area) {
            let count = capacity(area, s).min(self.levels.len());
            bars(area, s, self.levels, count, |index, mut bar, level| {
                let part = s.animate(ui, id.with(index), level);
                bar.set_top(bar.bottom() - (part * bar.height()).max(s.m.stroke).min(bar.height()));
                ui.painter().rect_filled(
                    bar,
                    s.m.cell_radius,
                    s.t.muted.lerp_to_gamma(s.t.accent, part),
                );
            });
        }
        r
    }
}

/// How many bars of the token width fit side by side.
fn capacity(area: Rect, s: Skin) -> usize {
    let gap = s.m.bar_gap.max(0.);
    (((area.width() + gap) / (s.m.bar.max(1.) + gap)).floor() as usize).max(1)
}

// The product can exceed usize on wasm32 even when the sample buffer fits.
fn boundary(i: usize, samples: usize, count: usize) -> usize {
    (i as u64 * samples as u64 / count as u64) as usize
}

fn bars(
    area: Rect,
    s: Skin,
    samples: &[f32],
    count: usize,
    mut paint: impl FnMut(usize, Rect, f32),
) {
    if samples.is_empty() || !area.is_positive() {
        return;
    }
    let gap = s.m.bar_gap.max(0.);
    let stride = (area.width() + gap) / count as f32;
    // A whole width keeps every bar equally thick after rounding to pixels.
    let width = (stride - gap).round().max(1.);
    for i in 0..count {
        let start = boundary(i, samples.len(), count);
        let end = boundary(i + 1, samples.len(), count).max(start + 1);
        let peak = samples[start..end]
            .iter()
            .map(|v| fraction(v.abs()))
            .fold(0., f32::max);
        let bar = Rect::from_min_size(
            area.min + vec2(i as f32 * stride, 0.),
            vec2(width, area.height()),
        );
        paint(i, bar, peak);
    }
}

/// The current level with a marker that holds the recent peak.
#[must_use]
pub struct LevelMeter {
    key: Id,
    level: f32,
    hold: Option<f32>,
    style: WidgetStyle,
}
impl LevelMeter {
    pub fn new(key: impl Hash + Debug, level: f32) -> Self {
        Self {
            key: Id::unique(key),
            level,
            hold: None,
            style: WidgetStyle::default(),
        }
    }
    /// Seconds before the peak marker falls back to the current level.
    pub fn peak_hold(mut self, seconds: f32) -> Self {
        self.hold = Some(seconds);
        self
    }
    pub fn style(mut self, style: WidgetStyle) -> Self {
        self.style = style;
        self
    }
}
#[derive(Clone, Copy, Default)]
struct Peak {
    level: f32,
    until: f64,
}
impl Peak {
    fn update(&mut self, level: f32, now: f64, hold: f32) -> f32 {
        if level >= self.level || now >= self.until {
            self.level = level;
            self.until = now + f64::from(hold);
        }
        self.level
    }
}
impl Widget for LevelMeter {
    fn ui(self, ui: &mut Ui) -> Response {
        let s = self.style.resolve(ui);
        let area = s.area(ui, s.t.height);
        let id = ui.make_persistent_id(("meter", self.key));
        let r = ui.interact(area, id, Sense::hover());
        let level = fraction(self.level);
        r.widget_info(|| reading(ui, Role::Meter, level));
        if !ui.is_rect_visible(area) || !area.is_positive() {
            return r;
        }
        let now = ui.input(|i| i.time);
        let hold = self.hold.unwrap_or(s.m.peak_hold).max(0.);
        let peak = ui.data_mut(|d| {
            let state = d.get_temp_mut_or_default::<Peak>(id);
            state.update(level, now, hold);
            *state
        });
        if peak.level > level
            && let Ok(delay) = Duration::try_from_secs_f64(peak.until - now)
        {
            ui.ctx().request_repaint_after(delay);
        }
        let part = s.animate(ui, id, level);
        track(ui, area, 1., s.m.track, s.t.border);
        track(ui, area, part, s.m.track, s.t.accent);
        let width = s.m.stroke.min(area.width());
        let x = area.left() + width / 2. + (area.width() - width) * peak.level.max(part);
        let size = vec2(width, (s.m.track + s.t.gap).min(area.height()));
        ui.painter().rect_filled(
            Rect::from_center_size(pos2(x, area.center().y), size),
            s.m.cell_radius,
            s.t.ink,
        );
        r
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn final_bar_covers_the_tail_of_a_long_recording() {
        let count = 200;
        let samples = 22_000_000;
        assert_eq!(super::boundary(count - 1, samples, count), 21_890_000);
        assert_eq!(super::boundary(count, samples, count), samples);
    }

    #[test]
    fn peak_expires_without_extending_on_quiet_samples() {
        let mut peak = super::Peak::default();
        assert_eq!(peak.update(0.9, 0., 1.), 0.9);
        assert_eq!(peak.update(0.2, 0.8, 1.), 0.9);
        assert_eq!(peak.update(0.1, 1., 1.), 0.1);
    }
}
