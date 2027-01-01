use crate::input::{capture_arrows, pointer, reading};
use crate::paint::{FRAME, Pulse, focus, focus_rect};
use crate::tokens::{SEGMENT_RADIUS, Tokens};
use crate::{Easing, Effects, Icon, Theme, fraction, icon, text};
use egui::{
    Align2, Color32, CursorIcon, FontId, Id, Key, Rect, Response, Role, Sense, Stroke, Ui,
    WidgetInfo, pos2, vec2,
};
use std::ops::RangeInclusive;

const LABEL_WEIGHT: f32 = 500.0;
const BADGE_WEIGHT: f32 = 600.0;
/// Space kept around a control that scrolls into view with the focus.
const SCROLL_MARGIN: f32 = 6.0;
/// The side of a check mark in text sizes. The numbers below are parts of this side.
const MARK_SIDE: f32 = 1.4;
const MARK_RADIUS: f32 = 0.32;
/// How far the mark moves towards the accent under the pointer.
const MARK_HOVER: f32 = 0.18;
/// The check mark grows from the first size by the second.
const CHECK: [f32; 2] = [0.6, 0.32];
const RADIO_RING: f32 = 0.44;
const RADIO_DOT: f32 = 0.26;
const RADIO_STROKE: f32 = 1.8;
/// The radius of a slider thumb: parts of the height and of the width, and the limit.
const THUMB_HEIGHT: f32 = 0.32;
const THUMB_WIDTH: f32 = 0.25;
const MAX_THUMB: f32 = 12.0;
/// The thumb at rest is smaller and grows to its full radius under the pointer.
const THUMB_REST: f32 = 0.82;
/// The thickness of the slider track in thumb radii.
const SLIDER_TRACK: f32 = 0.5;
/// The step of the arrow keys without a step of the application.
const KEY_STEP: f32 = 0.01;
/// The spinner: its radius as a part of the side, its line as a part of the radius.
const SPINNER_RADIUS: f32 = 0.44;
const SPINNER_STROKE: f32 = 0.2;
const SPINNER_POINTS: usize = 32;
/// Radians between two points of the arc.
const SPINNER_STEP: f32 = 0.09;

/// Local overrides for a keyed control. Unset colors follow the nearest [`Tokens`].
#[derive(Clone, Copy, Debug)]
pub struct ControlStyle {
    pub accent: Option<Color32>,
    pub fill: Option<Color32>,
    pub ink: Option<Color32>,
    pub radius: u8,
    pub size: f32,
    pub gap: f32,
    pub duration: Option<f32>,
    pub easing: Option<Easing>,
}
impl Default for ControlStyle {
    fn default() -> Self {
        Self {
            accent: None,
            fill: None,
            ink: None,
            radius: SEGMENT_RADIUS,
            size: 15.0,
            gap: 10.0,
            duration: None,
            easing: None,
        }
    }
}

/// A control positioned in egui points. Use a persistent record key independent of its text.
#[derive(Clone, Copy, Debug)]
#[must_use]
pub struct Control {
    pub(crate) key: Id,
    pub(crate) area: Rect,
    pub(crate) style: ControlStyle,
    pub(crate) enabled: bool,
}

impl Control {
    pub fn new(key: impl std::hash::Hash + std::fmt::Debug, area: Rect) -> Self {
        Self {
            key: Id::unique(key),
            area,
            style: ControlStyle::default(),
            enabled: true,
        }
    }
    pub fn style(mut self, style: ControlStyle) -> Self {
        self.style = style;
        self
    }
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    pub(crate) fn id(self, ui: &Ui, kind: &str) -> Id {
        ui.make_persistent_id(("bitrix", kind, self.key))
    }
    fn duration(self, default: f32) -> f32 {
        crate::theme::duration(default, self.style.duration)
    }

    /// Tokens, then accent, ink and fill after the overrides and the disabled state.
    fn colors(self, ui: &Ui) -> (Tokens, Color32, Color32, Color32) {
        let t = Tokens::current(ui);
        let mut accent = self.style.accent.unwrap_or(t.accent);
        let mut ink = self.style.ink.unwrap_or(t.ink);
        let fill = self.style.fill.unwrap_or(t.border);
        if !self.enabled || !ui.is_enabled() {
            accent = t.muted;
            ink = t.muted;
        }
        (t, accent, ink, fill)
    }

    fn interact(self, ui: &Ui, id: Id, sense: Sense) -> Response {
        let response = ui.interact(
            self.area,
            id,
            if self.enabled { sense } else { Sense::hover() },
        );
        if self.enabled && ui.is_enabled() {
            if response.gained_focus() && !ui.clip_rect().contains_rect(self.area) {
                ui.scroll_to_rect(self.area.expand(SCROLL_MARGIN), None);
            }
            response.on_hover_cursor(CursorIcon::PointingHand)
        } else {
            if response.has_focus() {
                response.surrender_focus();
            }
            response
        }
    }

    pub fn checkbox(self, ui: &Ui, label: &str, value: &mut bool) -> Response {
        let mut response = self.interact(ui, self.id(ui, "check"), Sense::click());
        if self.enabled && response.clicked() {
            *value = !*value;
            response.mark_changed();
        }
        self.indicator(ui, &response, label, *value, false);
        response
    }

    /// Select any comparable value. Use a distinct key for each option.
    pub fn radio<T: PartialEq>(self, ui: &Ui, label: &str, selected: &mut T, value: T) -> Response {
        let mut response = self.interact(ui, self.id(ui, "radio"), Sense::click());
        let mut checked = *selected == value;
        if self.enabled && !checked && response.clicked() {
            *selected = value;
            checked = true;
            response.mark_changed();
        }
        self.indicator(ui, &response, label, checked, true);
        response
    }

    fn indicator(self, ui: &Ui, response: &Response, label: &str, checked: bool, radio: bool) {
        let role = if radio {
            Role::RadioButton
        } else {
            Role::CheckBox
        };
        response.widget_info(|| {
            WidgetInfo::selected(role, self.enabled && ui.is_enabled(), checked, label)
        });
        let (tokens, accent, ink, fill) = self.colors(ui);
        let fx = Effects::current(ui.ctx());
        let t = self.style.easing.unwrap_or(fx.toggle).toggle(
            ui.ctx(),
            response.id,
            checked,
            self.duration(Theme::current(ui.ctx()).motion.toggle),
        );
        let h = fx.hover.toggle(
            ui.ctx(),
            response.id.with("hover"),
            self.enabled && response.hovered(),
            Theme::current(ui.ctx()).motion.hover,
        );
        let r = self.area;
        let side = r
            .width()
            .min(r.height())
            .min(self.style.size * MARK_SIDE)
            .max(0.0);
        let center = r.left_center() + vec2(side * 0.5, 0.0);
        let square = Rect::from_center_size(center, vec2(side, side));
        let p = ui.painter().with_clip_rect(r.intersect(ui.clip_rect()));
        let bg = fill.lerp_to_gamma(accent, MARK_HOVER * h);
        if radio {
            p.circle_stroke(
                center,
                side * RADIO_RING,
                Stroke::new(RADIO_STROKE, bg.lerp_to_gamma(accent, t)),
            );
            p.circle_filled(center, side * RADIO_DOT * t, accent);
        } else {
            p.rect_filled(
                square,
                self.style.radius.min((side * MARK_RADIUS) as u8),
                bg.lerp_to_gamma(accent, t),
            );
            if t > 0.0 {
                icon(
                    &p,
                    Icon::Check,
                    center,
                    side * (CHECK[0] + CHECK[1] * t),
                    tokens.background.gamma_multiply(t),
                );
            }
        }
        let offset = side + self.style.gap.max(0.0);
        if r.width() > offset {
            text(label)
                .size(self.style.size)
                .weight(LABEL_WEIGHT)
                .width(r.width() - offset)
                .color(ink)
                .at(&p, r.left_center() + vec2(offset, 0.0), Align2::LEFT_CENTER);
        }
        focus(ui, response, self.style.radius);
    }

    /// A single-line editor with native egui selection, paste, undo and IME handling.
    pub fn text_field(
        self,
        ui: &mut Ui,
        hint: &str,
        value: &mut String,
        password: bool,
    ) -> Response {
        let (tokens, _, ink, _) = self.colors(ui);
        let r = self.area;
        let id = self.id(ui, "input");
        let mut child = ui.new_child(egui::UiBuilder::new().id_salt(id).max_rect(r));
        if !self.enabled {
            child.disable();
        }
        // TextEdit processes input before it gives up last frame's focus.
        if !child.is_enabled() {
            child.memory_mut(|m| m.surrender_focus(id));
        }
        child.set_clip_rect(r.intersect(ui.clip_rect()));
        // egui derives the hint from this color, which otherwise follows the system theme.
        child.visuals_mut().override_text_color = Some(tokens.muted);
        let pad = self.style.gap.clamp(0.0, r.width().max(0.0) / 4.0);
        child.painter().rect_filled(
            r,
            self.style.radius,
            self.style.fill.unwrap_or(tokens.surface),
        );
        let editor = egui::TextEdit::singleline(value)
            .id(id)
            .interactive(child.is_enabled())
            .password(password)
            .hint_text(hint.to_owned())
            .font(FontId::new(
                self.style.size,
                Theme::current(ui.ctx()).family,
            ))
            .frame(egui::Frame::NONE.inner_margin(egui::Margin::symmetric(pad as i8, 0)))
            .text_color(ink)
            .align(Align2::LEFT_CENTER)
            .desired_width(r.width())
            .min_size(r.size());
        let response = child.add(editor);
        focus_rect(ui, &response, r, self.style.radius);
        response
    }

    /// Horizontal slider. Supports descending ranges, arrow keys and Home/End.
    /// A nonpositive step enables continuous dragging.
    pub fn slider(
        self,
        ui: &Ui,
        label: &str,
        value: &mut f32,
        range: RangeInclusive<f32>,
        step: f32,
    ) -> Response {
        let (start, end) = range.into_inner();
        let span = end - start;
        let active = self.enabled && ui.is_enabled() && span.is_finite() && span != 0.0;
        let mut response =
            self.enabled(active)
                .interact(ui, self.id(ui, "slider"), Sense::click_and_drag());
        let r = self.area;
        let radius = (r.height() * THUMB_HEIGHT)
            .min(r.width() * THUMB_WIDTH)
            .clamp(0.0, MAX_THUMB);
        let x = r.left() + radius..=r.right() - radius;
        let delta = if step.is_finite() && step > 0.0 {
            step / span.abs()
        } else {
            0.0
        };
        let mut t = fraction((*value - start) / span);
        if active {
            let mut input = None;
            if let Some(pos) = pointer(ui, &response) {
                let raw = egui::remap_clamp(pos.x, x.clone(), 0.0..=1.0);
                input = Some(if delta > 0.0 && raw < 1.0 {
                    (raw / delta).round() * delta
                } else {
                    raw
                });
                response.request_focus();
            }
            if response.has_focus() {
                capture_arrows(ui, response.id);
                ui.input_mut(|i| {
                    let n = if delta > 0.0 { delta } else { KEY_STEP };
                    let mut pressed = |k| i.consume_key(egui::Modifiers::NONE, k);
                    if pressed(Key::ArrowLeft) {
                        input = Some(t - n);
                    }
                    if pressed(Key::ArrowRight) {
                        input = Some(t + n);
                    }
                    if pressed(Key::Home) {
                        input = Some(0.0);
                    }
                    if pressed(Key::End) {
                        input = Some(1.0);
                    }
                });
            }
            if let Some(v) = input {
                t = fraction(v);
                let next = egui::lerp(start..=end, t);
                if next != *value {
                    *value = next;
                    response.mark_changed();
                }
            }
        }
        response.widget_info(|| WidgetInfo::slider(active, *value as f64, label));
        let (tokens, accent, _, fill) = self.enabled(active).colors(ui);
        let p = ui.painter();
        let center = pos2(egui::lerp(x.clone(), t), r.center().y);
        let track = Rect::from_center_size(
            r.center(),
            vec2((r.width() - radius * 2.0).max(0.0), radius * SLIDER_TRACK),
        );
        p.rect_filled(track, self.style.radius, fill);
        p.rect_filled(
            Rect::from_min_max(track.min, pos2(center.x, track.bottom())),
            self.style.radius,
            accent,
        );
        let hover = self
            .style
            .easing
            .unwrap_or_else(|| Effects::current(ui.ctx()).hover)
            .toggle(
                ui.ctx(),
                response.id.with("hover"),
                active && (response.hovered() || response.dragged()),
                self.duration(Theme::current(ui.ctx()).motion.hover),
            );
        let thumb = radius * egui::lerp(THUMB_REST..=1.0, hover);
        p.circle_filled(center, thumb, accent);
        p.circle_stroke(center, thumb, Stroke::new(1.0, tokens.background));
        focus(ui, &response, self.style.radius);
        response
    }

    pub fn badge(self, ui: &Ui, label: &str) {
        let (tokens, accent, _, _) = self.colors(ui);
        let p = ui.painter();
        let r = self.area;
        p.rect_filled(
            r,
            self.style.radius,
            self.style.fill.unwrap_or(tokens.border),
        );
        text(label)
            .weight(BADGE_WEIGHT)
            .size(self.style.size)
            .width((r.width() - self.style.gap * 2.0).max(0.0))
            .color(self.style.ink.unwrap_or(accent))
            .at(
                &p.with_clip_rect(r.intersect(ui.clip_rect())),
                r.center(),
                Align2::CENTER_CENTER,
            );
    }

    pub fn progress_bar(self, ui: &Ui, part: f32) {
        let (_, accent, _, fill) = self.colors(ui);
        let r = self.area;
        let id = self.id(ui, "bar");
        let part = fraction(part);
        ui.interact(r, id, Sense::hover())
            .widget_info(|| reading(ui, Role::ProgressIndicator, part));
        if !ui.is_rect_visible(r) || !r.is_positive() {
            return;
        }
        let t = self
            .style
            .easing
            .unwrap_or_else(|| Effects::current(ui.ctx()).progress)
            .value(
                ui.ctx(),
                id,
                part,
                self.duration(Theme::current(ui.ctx()).motion.progress),
            );
        ui.painter().rect_filled(r, self.style.radius, fill);
        if t > 0.0 {
            ui.painter().rect_filled(
                Rect::from_min_size(r.min, vec2(r.width() * t, r.height())),
                self.style.radius,
                accent,
            );
        }
    }

    /// An indeterminate indicator that stops repainting when hidden or motion is off.
    pub fn spinner(self, ui: &Ui) {
        let (_, accent, _, fill) = self.colors(ui);
        let r = self.area;
        if !ui.is_rect_visible(r) || !r.is_positive() {
            return;
        }
        let angle = Pulse::current(ui).map_or(0.0, |pulse| pulse.angle(ui, FRAME));
        let radius = r.width().min(r.height()) * SPINNER_RADIUS;
        let stroke = radius * SPINNER_STROKE;
        ui.painter()
            .circle_stroke(r.center(), radius, Stroke::new(stroke, fill));
        let points = (0..=SPINNER_POINTS)
            .map(|i| r.center() + egui::Vec2::angled(angle + i as f32 * SPINNER_STEP) * radius)
            .collect();
        ui.painter().line(points, Stroke::new(stroke, accent));
    }
}

impl Tokens {
    pub fn control_style(self) -> ControlStyle {
        ControlStyle {
            size: self.font_size,
            radius: self.radius,
            gap: self.gap,
            ink: Some(self.ink),
            accent: Some(self.accent),
            ..Default::default()
        }
    }
}
