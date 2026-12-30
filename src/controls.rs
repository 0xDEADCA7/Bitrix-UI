use crate::{Easing, Effects, Icon, Theme, focus, fraction, icon, text};
use egui::{
    Align2, Color32, CursorIcon, FontId, Id, Key, Rect, Response, Role, Sense, Stroke, Ui,
    WidgetInfo, pos2, vec2,
};
use std::ops::RangeInclusive;

/// Local overrides for a keyed control. Unset colors follow the active theme.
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
            radius: crate::buttons::SEGMENT_RADIUS,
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
    key: Id,
    area: Rect,
    style: ControlStyle,
    enabled: bool,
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

    fn id(self, ui: &Ui, kind: &str) -> Id {
        ui.make_persistent_id(("bitrix", kind, self.key))
    }
    fn duration(self, default: f32) -> f32 {
        crate::theme::duration(default, self.style.duration)
    }

    fn colors(self, ui: &Ui) -> (Theme, Color32, Color32, Color32) {
        let t = Theme::current(ui.ctx());
        let mut accent = self.style.accent.unwrap_or(t.text);
        let mut ink = self.style.ink.unwrap_or(t.text);
        let fill = self.style.fill.unwrap_or(t.raised);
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
                ui.scroll_to_rect(self.area.expand(6.0), None);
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
        let (theme, accent, ink, fill) = self.colors(ui);
        let fx = Effects::current(ui.ctx());
        let t = self.style.easing.unwrap_or(fx.toggle).toggle(
            ui.ctx(),
            response.id,
            checked,
            self.duration(theme.motion.toggle),
        );
        let h = fx.hover.toggle(
            ui.ctx(),
            response.id.with("hover"),
            self.enabled && response.hovered(),
            theme.motion.hover,
        );
        let r = self.area;
        let side = r
            .width()
            .min(r.height())
            .min(self.style.size * 1.4)
            .max(0.0);
        let center = r.left_center() + vec2(side * 0.5, 0.0);
        let square = Rect::from_center_size(center, vec2(side, side));
        let p = ui.painter().with_clip_rect(r.intersect(ui.clip_rect()));
        let bg = fill.lerp_to_gamma(accent, 0.18 * h);
        if radio {
            p.circle_stroke(
                center,
                side * 0.44,
                Stroke::new(1.8, bg.lerp_to_gamma(accent, t)),
            );
            p.circle_filled(center, side * 0.26 * t, accent);
        } else {
            p.rect_filled(
                square,
                self.style.radius.min((side * 0.32) as u8),
                bg.lerp_to_gamma(accent, t),
            );
            if t > 0.0 {
                icon(
                    &p,
                    Icon::Check,
                    center,
                    side * (0.6 + 0.32 * t),
                    theme.background.gamma_multiply(t),
                );
            }
        }
        let offset = side + self.style.gap.max(0.0);
        if r.width() > offset {
            text(label)
                .size(self.style.size)
                .weight(500.0)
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
        let (theme, _, ink, _) = self.colors(ui);
        let r = self.area;
        let id = self.id(ui, "input");
        let mut child = ui.new_child(egui::UiBuilder::new().id_salt(id).max_rect(r));
        if !self.enabled {
            child.disable();
        }
        child.set_clip_rect(r.intersect(ui.clip_rect()));
        // egui derives the hint from this color, which otherwise follows the system theme.
        child.visuals_mut().override_text_color = Some(theme.muted);
        let pad = self.style.gap.clamp(0.0, r.width().max(0.0) / 4.0);
        child.painter().rect_filled(
            r,
            self.style.radius,
            self.style.fill.unwrap_or(theme.surface),
        );
        let editor = egui::TextEdit::singleline(value)
            .id(id)
            .password(password)
            .hint_text(hint.to_owned())
            .font(FontId::new(self.style.size, theme.family))
            .frame(egui::Frame::NONE.inner_margin(egui::Margin::symmetric(pad as i8, 0)))
            .text_color(ink)
            .align(Align2::LEFT_CENTER)
            .desired_width(r.width())
            .min_size(r.size());
        let response = child.add(editor);
        crate::focus_rect(ui, &response, r, self.style.radius);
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
        let radius = (r.height() * 0.32).min(r.width() * 0.25).clamp(0.0, 12.0);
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
                    let n = if delta > 0.0 { delta } else { 0.01 };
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
        let (theme, accent, _, fill) = self.enabled(active).colors(ui);
        let p = ui.painter();
        let center = pos2(egui::lerp(x.clone(), t), r.center().y);
        let track = Rect::from_center_size(
            r.center(),
            vec2((r.width() - radius * 2.0).max(0.0), radius * 0.5),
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
                self.duration(theme.motion.hover),
            );
        p.circle_filled(center, radius * (0.82 + hover * 0.18), accent);
        p.circle_stroke(
            center,
            radius * (0.82 + hover * 0.18),
            Stroke::new(1.0, theme.background),
        );
        focus(ui, &response, self.style.radius);
        response
    }

    /// Segmented tabs. Use [`crate::Tabs`] for the underline variant.
    pub fn tabs(self, ui: &Ui, labels: &[&str], selected: &mut usize) -> bool {
        crate::widgets::indexed_tabs(
            ui,
            self.id(ui, "tabs"),
            self.area,
            labels,
            selected,
            self.style,
            self.enabled,
        )
    }

    pub fn badge(self, ui: &Ui, label: &str) {
        let (theme, accent, _, _) = self.colors(ui);
        let p = ui.painter();
        let r = self.area;
        p.rect_filled(
            r,
            self.style.radius,
            self.style.fill.unwrap_or(theme.raised),
        );
        text(label)
            .weight(600.0)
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
        let (theme, accent, _, fill) = self.colors(ui);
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
            .value(ui.ctx(), id, part, self.duration(theme.motion.progress));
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
        let (theme, accent, _, fill) = self.colors(ui);
        let r = self.area;
        if !ui.is_rect_visible(r) || !r.is_positive() {
            return;
        }
        let speed = theme.motion.pulse;
        let mut angle = 0.0;
        if speed.is_finite() && speed != 0.0 {
            angle = (ui.input(|i| i.time) * speed % std::f64::consts::TAU) as f32;
            ui.ctx()
                .request_repaint_after(std::time::Duration::from_millis(16));
        }
        let radius = r.width().min(r.height()) * 0.44;
        let stroke = radius * 0.2;
        ui.painter()
            .circle_stroke(r.center(), radius, Stroke::new(stroke, fill));
        let points = (0..=32)
            .map(|i| r.center() + egui::Vec2::angled(angle + i as f32 * 0.09) * radius)
            .collect();
        ui.painter().line(points, Stroke::new(stroke, accent));
    }
}

/// Handle activation before painting so only one option appears selected.
pub(crate) fn selection(ui: &Ui, cells: &[Response]) -> Option<usize> {
    for (i, cell) in cells.iter().enumerate() {
        if cell.clicked() {
            cell.request_focus();
            return Some(i);
        }
        if !cell.has_focus() {
            continue;
        }
        capture_arrows(ui, cell.id);
        let next = ui.input_mut(|input| {
            let mut pressed = |key| input.consume_key(egui::Modifiers::NONE, key);
            let n = cells.len();
            if pressed(Key::ArrowLeft) {
                Some((i + n - 1) % n)
            } else if pressed(Key::ArrowRight) {
                Some((i + 1) % n)
            } else if pressed(Key::Home) {
                Some(0)
            } else if pressed(Key::End) {
                Some(n - 1)
            } else {
                None
            }
        });
        if let Some(index) = next {
            cells[index].request_focus();
            return Some(index);
        }
    }
    None
}

/// Where the primary button holds the widget. Other buttons must not change values.
pub(crate) fn pointer(ui: &Ui, r: &Response) -> Option<egui::Pos2> {
    let primary = ui.input(|i| i.pointer.primary_down() || i.pointer.primary_released());
    r.interact_pointer_pos().filter(|_| primary)
}

/// What a screen reader announces for a read-only share of a whole.
pub(crate) fn reading(ui: &Ui, role: Role, part: f32) -> WidgetInfo {
    WidgetInfo {
        value: Some(f64::from(part)),
        ..WidgetInfo::labeled(role, ui.is_enabled(), format!("{:.0}%", part * 100.))
    }
}

pub(crate) fn capture_arrows(ui: &Ui, id: Id) {
    ui.memory_mut(|m| {
        m.set_focus_lock_filter(
            id,
            egui::EventFilter {
                horizontal_arrows: true,
                ..Default::default()
            },
        )
    });
}
