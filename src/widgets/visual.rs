use super::{Tokens, reserve};
use crate::{Easing, Effects, Metrics, Theme, fraction, theme::duration};
use egui::{
    Color32, Id, Key, Pos2, Rect, Response, Role, Sense, Stroke, Ui, Vec2, WidgetInfo, vec2,
};

/// Local overrides, resolved against the nearest Tokens scope and the context theme.
#[derive(Clone, Copy, Default, Debug)]
pub struct WidgetStyle {
    pub tokens: Option<Tokens>,
    pub metrics: Option<Metrics>,
    pub width: Option<f32>,
    pub height: Option<f32>,
    /// Seconds. Zero disables transitions without shortening functional timers.
    pub duration: Option<f32>,
    pub easing: Option<Easing>,
}

#[derive(Clone, Copy)]
pub(super) struct Skin {
    pub t: Tokens,
    pub m: Metrics,
    pub seconds: f32,
    pub hover: f32,
    pub ease: Easing,
    pub hover_ease: Easing,
    pub mix: f32,
    pub press: f32,
    pub width: Option<f32>,
    pub height: Option<f32>,
}

impl WidgetStyle {
    pub(super) fn resolve(self, ui: &Ui) -> Skin {
        let motion = Theme::current(ui.ctx()).motion;
        let fx = Effects::current(ui.ctx());
        Skin {
            t: self.tokens.unwrap_or_else(|| Tokens::current(ui)),
            m: self.metrics.unwrap_or_else(|| Metrics::current(ui.ctx())),
            seconds: duration(motion.progress, self.duration),
            hover: duration(motion.hover, self.duration),
            ease: self.easing.unwrap_or(fx.progress),
            hover_ease: self.easing.unwrap_or(fx.hover),
            mix: fraction(fx.hover_mix),
            press: fraction(fx.press_mix),
            width: self.width,
            height: self.height,
        }
    }
}

impl Skin {
    pub fn area(self, ui: &mut Ui, height: f32) -> Rect {
        reserve(ui, self.width, self.height.unwrap_or(height))
    }
    pub fn square(self, ui: &mut Ui) -> Rect {
        let side = self
            .height
            .or(self.width)
            .unwrap_or(self.m.dial)
            .min(ui.available_width());
        reserve(ui, Some(side), side)
    }
    pub fn feedback(self, ui: &Ui, r: &Response) -> f32 {
        let target = if !ui.is_enabled() {
            0.
        } else if r.is_pointer_button_down_on() {
            self.press
        } else if r.hovered() || r.has_focus() {
            self.mix
        } else {
            0.
        };
        self.hover_ease
            .animate(ui.ctx(), r.id.with("feedback"), target, self.hover)
    }
    pub fn animate(self, ui: &Ui, id: Id, goal: f32) -> f32 {
        self.ease.animate(ui.ctx(), id, goal, self.seconds)
    }
    pub fn reveal(self, ui: &Ui, id: Id) -> f32 {
        let now = ui.input(|i| i.time);
        let start = ui.data_mut(|d| *d.get_temp_mut_or_insert_with(id.with("start"), || now));
        self.phase(ui, now - start)
    }
    pub fn phase(self, ui: &Ui, elapsed: f64) -> f32 {
        if self.seconds <= 0. || !self.seconds.is_finite() {
            return 1.;
        }
        let part = fraction(elapsed as f32 / self.seconds);
        if part < 1. {
            ui.ctx().request_repaint();
        }
        self.ease.sample(part)
    }
}

pub(super) fn drag(ui: &Ui, area: Rect, id: Id) -> Response {
    let response = ui.interact(area, id, Sense::click_and_drag());
    if !ui.is_enabled() {
        response.surrender_focus();
        return response;
    }
    if response.is_pointer_button_down_on() || response.clicked() {
        response.request_focus();
    }
    if response.gained_focus() && !ui.clip_rect().contains_rect(area) {
        ui.scroll_to_rect(area, None);
    }
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// Where the primary button holds the widget. Other buttons must not change values.
pub(super) fn pointer(ui: &Ui, r: &Response) -> Option<Pos2> {
    let primary = ui.input(|i| i.pointer.primary_down() || i.pointer.primary_released());
    r.interact_pointer_pos().filter(|_| primary)
}

pub(super) fn adjust(ui: &Ui, r: &Response, part: f32) -> Option<f32> {
    if !r.has_focus() || !ui.is_enabled() {
        return None;
    }
    crate::controls::capture_arrows(ui, r.id);
    // One percent of the range per arrow press, like Control::slider.
    const STEP: f32 = 0.01;
    ui.input_mut(|i| {
        let mut key = |k| i.consume_key(egui::Modifiers::NONE, k);
        if key(Key::Home) {
            Some(0.)
        } else if key(Key::End) {
            Some(1.)
        } else if key(Key::ArrowLeft) {
            Some(fraction(part - STEP))
        } else if key(Key::ArrowRight) {
            Some(fraction(part + STEP))
        } else {
            None
        }
    })
}

/// What a screen reader announces for a read-only share of a whole.
pub(super) fn reading(ui: &Ui, role: Role, part: f32) -> WidgetInfo {
    WidgetInfo {
        value: Some(f64::from(part)),
        ..WidgetInfo::labeled(role, ui.is_enabled(), format!("{:.0}%", part * 100.))
    }
}

pub(super) fn arc(ui: &Ui, r: Rect, angles: std::ops::RangeInclusive<f32>, stroke: Stroke) {
    let radius = (r.width().min(r.height()) - stroke.width) / 2.;
    if radius <= 0. || angles.is_empty() || angles.start() == angles.end() {
        return;
    }
    // At most a few logical pixels between vertices even on a large dial.
    let segments = ((angles.end() - angles.start()) * radius).ceil() as usize;
    let points = (0..=segments)
        .map(|i| {
            let angle = egui::lerp(angles.clone(), i as f32 / segments as f32);
            r.center() + Vec2::angled(angle) * radius
        })
        .collect();
    ui.painter().line(points, stroke);
}

pub(super) fn track(ui: &Ui, area: Rect, part: f32, thickness: f32, color: Color32) {
    let size = vec2(area.width() * fraction(part), thickness.min(area.height()));
    let bar = Rect::from_center_size(area.left_center() + vec2(size.x / 2., 0.), size);
    ui.painter()
        .rect_filled(bar, (size.y / 2.).round() as u8, color);
}
