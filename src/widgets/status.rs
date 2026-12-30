use super::{
    WidgetStyle,
    visual::{reading, track},
};
use crate::{Icon, Theme, fraction, icon, text, theme::duration};
use egui::{
    Align2, Color32, Id, Mesh, Rect, Response, Role, Sense, Stroke, Ui, Widget, WidgetInfo, pos2,
    vec2,
};
use std::{fmt::Debug, hash::Hash, time::Duration};

/// A portrait and two text placeholders share one continuous band of light.
#[must_use]
#[derive(Default)]
pub struct LoadingCard {
    style: WidgetStyle,
}
impl LoadingCard {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn style(mut self, style: WidgetStyle) -> Self {
        self.style = style;
        self
    }
}

/// Fill a rounded shape column by column, so one mesh carries the whole gradient.
fn gradient(mesh: &mut Mesh, shape: Rect, radius: f32, step: f32, color: impl Fn(f32) -> Color32) {
    let columns = (shape.width() / step).ceil().max(1.) as usize;
    for i in 0..=columns {
        let x = egui::lerp(shape.x_range(), i as f32 / columns as f32);
        let edge = (x - shape.left()).min(shape.right() - x);
        let side = (radius - edge).clamp(0., radius);
        let inset = radius - (radius * radius - side * side).sqrt();
        let next = mesh.vertices.len() as u32;
        mesh.colored_vertex(pos2(x, shape.top() + inset), color(x));
        mesh.colored_vertex(pos2(x, shape.bottom() - inset), color(x));
        if i > 0 {
            mesh.add_triangle(next - 2, next - 1, next);
            mesh.add_triangle(next - 1, next, next + 1);
        }
    }
}

impl Widget for LoadingCard {
    fn ui(self, ui: &mut Ui) -> Response {
        let s = self.style.resolve(ui);
        let area = s.area(ui, s.m.card_height);
        let r = ui.interact(area, ui.auto_id_with("loading-card"), Sense::hover());
        if !ui.is_rect_visible(area) || !area.is_positive() {
            return r;
        }
        let period = duration(s.m.shimmer, self.style.duration);
        let speed = Theme::current(ui.ctx()).motion.pulse;
        let depth = fraction(crate::Effects::current(ui.ctx()).pulse_depth);
        let animate =
            speed.is_finite() && speed != 0. && period.is_finite() && period > 0. && depth > 0.;
        let band = area.width() * s.m.shimmer_width;
        let center = if animate {
            ui.ctx().request_repaint();
            let phase = ui.input(|i| (i.time / f64::from(period)).rem_euclid(1.) as f32);
            area.left() - band + (area.width() + band * 2.) * s.ease.sample(phase)
        } else {
            area.left()
        };
        let side = s.t.height.min(area.height()).min(area.width());
        let portrait =
            Rect::from_center_size(area.left_center() + vec2(side / 2., 0.), vec2(side, side));
        let space = (area.width() - side - s.t.gap).max(0.);
        let line = |ratio: f32, y: f32| {
            let w = space * ratio;
            Rect::from_center_size(
                portrait.right_center() + vec2(s.t.gap + w / 2., y),
                vec2(w, s.t.gap.min(side / 2.)),
            )
        };
        let p = ui.painter();
        let mut light = Mesh::default();
        for shape in [
            portrait,
            line(crate::theme::TITLE_FILL, -s.t.gap),
            line(crate::theme::DETAIL_FILL, s.t.gap),
        ] {
            if !shape.is_positive() {
                continue;
            }
            p.rect_filled(shape, s.t.radius, s.t.surface);
            if animate && band > 0. {
                let radius = f32::from(s.t.radius).min(shape.size().min_elem() / 2.);
                gradient(&mut light, shape, radius, s.m.stroke.max(1.), |x| {
                    let strength = (1. - (x - center).abs() / band).max(0.) * depth;
                    s.t.surface.lerp_to_gamma(s.t.border, strength)
                });
            }
        }
        p.add(egui::Shape::mesh(light));
        r
    }
}

/// A read-only process indicator. The application supplies the current zero-based step.
#[must_use]
pub struct Stepper<'a> {
    key: Id,
    labels: &'a [&'a str],
    current: usize,
    style: WidgetStyle,
}
impl<'a> Stepper<'a> {
    pub fn new(key: impl Hash + Debug, labels: &'a [&'a str], current: usize) -> Self {
        Self {
            key: Id::unique(key),
            labels,
            current,
            style: WidgetStyle::default(),
        }
    }
    pub fn style(mut self, style: WidgetStyle) -> Self {
        self.style = style;
        self
    }
}
impl Widget for Stepper<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let s = self.style.resolve(ui);
        let area = s.area(ui, s.m.card_height);
        let id = ui.make_persistent_id(("steps", self.key));
        let r = ui.interact(area, id, Sense::hover());
        r.widget_info(|| {
            let label = self.labels.get(self.current).copied().unwrap_or_default();
            let place = (self.current + 1).min(self.labels.len());
            let label = format!("{place}/{} {label}", self.labels.len());
            WidgetInfo::labeled(Role::Label, ui.is_enabled(), label)
        });
        if !ui.is_rect_visible(area) || self.labels.is_empty() || !area.is_positive() {
            return r;
        }
        let count = self.labels.len();
        let step = s.animate(ui, id, self.current.min(count) as f32);
        let w = area.width() / count as f32;
        let radius = s.t.font_size.min(w / 2.).min(area.height() / 4.);
        let first = area.min + vec2(w / 2., radius);
        let rail = Rect::from_min_size(
            first - vec2(0., s.m.stroke / 2.),
            vec2(area.width() - w, s.m.stroke),
        );
        if count > 1 {
            track(ui, rail, 1., s.m.stroke, s.t.border);
            track(ui, rail, step / (count - 1) as f32, s.m.stroke, s.t.accent);
        }
        let p = ui.painter().with_clip_rect(area.intersect(ui.clip_rect()));
        for (i, label) in self.labels.iter().enumerate() {
            let at = first + vec2(i as f32 * w, 0.);
            let active = fraction(step + 1. - i as f32);
            let fill = s.t.surface.lerp_to_gamma(s.t.accent, active);
            let color = s.t.muted.lerp_to_gamma(s.t.background, active);
            p.circle(at, radius, fill, Stroke::new(s.m.stroke, s.t.background));
            if step >= i as f32 + 1. {
                icon(&p, Icon::Check, at, radius, color);
            } else {
                text(&(i + 1).to_string())
                    .color(color)
                    .weight(s.m.weight)
                    .size(radius)
                    .at(&p, at, Align2::CENTER_CENTER);
            }
            text(label)
                .color(s.t.muted.lerp_to_gamma(s.t.ink, active))
                .size(s.t.font_size)
                .width((w - s.t.gap).max(0.))
                .at(&p, at + vec2(0., radius + s.t.gap / 2.), Align2::CENTER_TOP);
        }
        r
    }
}

struct Notice {
    message: String,
    lifetime: Duration,
    start: Option<f64>,
}

/// Application-owned notification queue. Each timer starts on first display.
#[derive(Default)]
pub struct ToastStack {
    entries: Vec<Notice>,
    style: WidgetStyle,
}
impl ToastStack {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn style(mut self, style: WidgetStyle) -> Self {
        self.style = style;
        self
    }
    pub fn push(&mut self, message: impl Into<String>, lifetime: Duration) {
        self.entries.push(Notice {
            message: message.into(),
            lifetime,
            start: None,
        });
    }
    pub fn len(&self) -> usize {
        self.entries.len()
    }
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
    pub fn clear(&mut self) {
        self.entries.clear();
    }
    pub fn show(&mut self, ui: &mut Ui) {
        let s = self.style.resolve(ui);
        let now = ui.input(|i| i.time);
        self.entries.retain_mut(|notice| {
            let age = (now - *notice.start.get_or_insert(now)).max(0.);
            let remaining = notice.lifetime.as_secs_f64() - age;
            if remaining <= 0. {
                return false;
            }
            let area = s.area(ui, s.t.height);
            ui.interact(area, ui.auto_id_with("toast"), Sense::hover())
                .widget_info(|| WidgetInfo::labeled(Role::Status, true, &notice.message));
            let anim = f64::from(s.seconds.max(0.));
            let visible = ui.is_rect_visible(area);
            let delay = if visible && remaining > anim {
                remaining - anim
            } else {
                remaining
            };
            if let Ok(delay) = Duration::try_from_secs_f64(delay) {
                ui.ctx().request_repaint_after(delay);
            }
            if visible {
                let alpha = s.phase(ui, age.min(remaining));
                let mut p = ui.painter().with_clip_rect(area.intersect(ui.clip_rect()));
                p.multiply_opacity(alpha);
                p.rect_filled(area, s.t.radius, s.t.surface);
                let center = area.left_center() + vec2(s.t.gap + s.t.font_size / 2., 0.);
                icon(&p, Icon::Check, center, s.t.font_size, s.t.accent);
                text(&notice.message)
                    .size(s.t.font_size)
                    .color(s.t.ink)
                    .width((area.width() - s.t.font_size - s.t.gap * 3.).max(0.))
                    .at(
                        &p,
                        area.left_center() + vec2(s.t.font_size + s.t.gap * 2., 0.),
                        Align2::LEFT_CENTER,
                    );
            }
            true
        });
    }
}

/// Phase between neighboring tiles of a running wave, radians.
const WAVE_STEP: f32 = 0.35;
/// The wave is slow, so half of the usual frame rate is enough.
const WAVE_FRAME: Duration = Duration::from_millis(33);

/// A task in one line of tiles. Without a known share a wave runs along them.
#[must_use]
pub struct TileProgress<'a> {
    key: Id,
    part: Option<f32>,
    label: &'a str,
    style: WidgetStyle,
}
impl<'a> TileProgress<'a> {
    pub fn new(key: impl Hash + Debug, part: Option<f32>) -> Self {
        Self {
            key: Id::unique(key),
            part: part.map(fraction),
            label: "",
            style: WidgetStyle::default(),
        }
    }
    /// The name of the task for a screen reader.
    pub fn label(mut self, label: &'a str) -> Self {
        self.label = label;
        self
    }
    pub fn style(mut self, style: WidgetStyle) -> Self {
        self.style = style;
        self
    }
}
impl Widget for TileProgress<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let s = self.style.resolve(ui);
        let area = s.area(ui, s.m.cell);
        let id = ui.make_persistent_id(("tiles", self.key));
        let r = ui.interact(area, id, Sense::hover());
        r.widget_info(|| {
            let role = Role::ProgressIndicator;
            let mut info = match self.part {
                Some(part) => reading(ui, role, part),
                None => WidgetInfo::labeled(role, ui.is_enabled(), ""),
            };
            let words = [self.label, info.label.as_deref().unwrap_or_default()];
            info.label = Some(words.join(" ").trim().to_owned());
            info
        });
        if !ui.is_rect_visible(area) || !area.is_positive() {
            return r;
        }
        let gap = s.m.cell_gap.max(0.);
        let count = ((area.width() + gap) / (s.m.cell + gap).max(1.)).floor();
        let count = count.max(1.);
        let step = (area.width() + gap) / count;
        let tile = vec2((step - gap).max(0.), area.height());

        let part = self.part.map(|part| s.animate(ui, id, part));
        let depth = fraction(crate::Effects::current(ui.ctx()).pulse_depth);
        let speed = Theme::current(ui.ctx()).motion.pulse;
        let runs = s.seconds > 0. && speed.is_finite() && speed != 0. && depth > 0.;
        let phase = if part.is_none() && runs {
            ui.ctx().request_repaint_after(WAVE_FRAME);
            (ui.input(|i| i.time) * speed % std::f64::consts::TAU) as f32
        } else {
            0.
        };
        for i in 0..count as usize {
            let place = i as f32;
            let light = match part {
                Some(part) => fraction(part * count - place),
                // The cube makes the crest narrow.
                None => ((phase - place * WAVE_STEP).sin() * 0.5 * depth + 0.5).powi(3),
            };
            let corner = area.min + vec2(place * step, 0.);
            ui.painter().rect_filled(
                Rect::from_min_size(corner, tile),
                s.m.cell_radius,
                s.t.border.lerp_to_gamma(s.t.accent, light),
            );
        }
        r
    }
}
