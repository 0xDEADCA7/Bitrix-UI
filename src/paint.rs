//! Painting shared by all components: feedback, focus, segments, arrows and the common pulse.
use crate::{Effects, Theme, Tokens, fraction, text};
use egui::{Color32, CornerRadius, Painter, Pos2, Rect, Response, Stroke, StrokeKind, Ui, Vec2};
use std::time::Duration;

/// Time between frames of a continuous animation.
pub(crate) const FRAME: Duration = Duration::from_millis(16);
/// The same for shapes that only change their shade.
pub(crate) const SLOW_FRAME: Duration = Duration::from_millis(33);

/// Фон с откликом на наведение, нажатие и фокус с клавиатуры.
pub fn plate(ui: &Ui, resp: &Response, radius: u8, fill: Color32) {
    let effects = Effects::current(ui.ctx());
    let t = effects.hover.toggle(
        ui.ctx(),
        resp.id.with("hover"),
        resp.sense.senses_click() && (resp.hovered() || resp.has_focus()),
        Theme::current(ui.ctx()).motion.hover,
    );
    let light = fill.intensity() > 0.5;
    let to = if light {
        Color32::WHITE
    } else {
        fill.lerp_to_gamma(Color32::WHITE, crate::fraction(effects.hover_mix))
    };
    let mut c = fill.lerp_to_gamma(to, t);
    if resp.is_pointer_button_down_on() {
        c = if light {
            Color32::from_gray(210)
        } else {
            fill.lerp_to_gamma(Color32::WHITE, crate::fraction(effects.press_mix))
        };
    }
    ui.painter()
        .rect_filled(resp.rect, CornerRadius::same(radius), c);
    focus(ui, resp, radius);
}

pub fn focus(ui: &Ui, resp: &Response, radius: u8) {
    focus_rect(ui, resp, resp.rect, radius);
}
pub(crate) fn focus_rect(ui: &Ui, resp: &Response, r: Rect, radius: u8) {
    if resp.has_focus() {
        let effects = Effects::current(ui.ctx());
        ui.painter().rect_stroke(
            r.expand(3.0),
            CornerRadius::same(radius.saturating_add(3)),
            Stroke::new(
                effects.focus_width.clamp(0.0, 12.0),
                effects
                    .focus_color
                    .unwrap_or_else(|| Tokens::from_theme(&crate::Theme::current(ui.ctx())).ink),
            ),
            StrokeKind::Middle,
        );
    }
}

pub(crate) const SEGMENT_INSET: u8 = 3;

// Keep arrow navigation after a pointer click, without adding a second
// outline to the light segment. Keyboard navigation always reveals focus.
pub(crate) fn segment_focus(ui: &Ui, response: &Response, radius: u8) {
    if !response.has_focus() {
        return;
    }
    let id = response.id.with("pointer-focus");
    if response.clicked_by(egui::PointerButton::Primary) {
        ui.data_mut(|d| d.insert_temp(id, true));
    } else if response.gained_focus()
        || ui.input(|input| {
            input
                .raw
                .events
                .iter()
                .any(|e| matches!(e, egui::Event::Key { pressed: true, .. }))
        })
    {
        ui.data_mut(|d| d.remove::<bool>(id));
    }
    if !ui.data(|d| d.get_temp::<bool>(id).unwrap_or_default()) {
        focus(ui, response, radius);
    }
}

pub(crate) fn segment_label(
    label: &str,
    size: f32,
    width: f32,
    idle: Color32,
    selected: Color32,
    proximity: f32,
) -> crate::Text<'_> {
    text(label)
        .size(size)
        .weight(500.0)
        .width((width - 6.0).max(0.0))
        .color(idle.lerp_to_gamma(selected, proximity))
}

/// An arrow without a tail. `tip` leads from the center to the point, `wing` across it.
pub(crate) fn chevron(p: &Painter, center: Pos2, tip: Vec2, wing: Vec2, stroke: Stroke) {
    p.line(
        vec![center - tip - wing, center + tip, center - tip + wing],
        stroke,
    );
}

/// The rhythm of everything that waits. Absent when the theme turns motion off.
#[derive(Clone, Copy)]
pub(crate) struct Pulse {
    speed: f64,
    pub depth: f32,
}
impl Pulse {
    pub fn current(ui: &Ui) -> Option<Self> {
        let speed = Theme::current(ui.ctx()).motion.pulse;
        let depth = fraction(Effects::current(ui.ctx()).pulse_depth);
        (speed.is_finite() && speed != 0.0).then_some(Self { speed, depth })
    }
    /// For effects that fade out completely with `Effects::pulse_depth`.
    pub fn visible(ui: &Ui) -> Option<Self> {
        Self::current(ui).filter(|pulse| pulse.depth > 0.0)
    }
    /// The angle of the wave now. Asks for the next frame.
    pub fn angle(self, ui: &Ui, frame: Duration) -> f32 {
        ui.ctx().request_repaint_after(frame);
        (ui.input(|i| i.time) * self.speed % std::f64::consts::TAU) as f32
    }
}
