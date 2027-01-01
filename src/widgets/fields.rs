use super::{Tokens, press, reserve};
use crate::paint::SEGMENT_INSET;
use crate::{ButtonStyle, Control, ControlStyle, Icon, Kind, button_with_id, focus, icon, text};
use egui::{Align2, Id, Key, Response, Role, Stroke, StrokeKind, Ui, Widget, WidgetInfo, vec2};
use std::{fmt::Debug, hash::Hash, ops::RangeInclusive};

const BUTTON_WEIGHT: f32 = 600.0;
/// Space on each side of the label of a button that fits its words.
const BUTTON_PADDING: f32 = 16.0;

/// The square at each side of a search, limited to a part of its width.
const SEARCH_SIDE_SHARE: f32 = 0.32;
/// The lens is drawn for a square of this side and grows with it up to the limit.
const LENS_GRID: f32 = 40.0;
const LENS_MAX_SCALE: f32 = 1.2;
const LENS_CENTER: f32 = 0.49;
const LENS_RADIUS: f32 = 6.0;
const LENS_HANDLE: [f32; 2] = [4.5, 9.0];
const LENS_STROKE: f32 = 1.65;
/// How far the text moves into the square of the lens.
const SEARCH_OVERLAP: f32 = 0.07;
const CLEAR_ICON: f32 = 22.0;
const SEARCH_OUTLINE: f32 = 1.4;

const CHIP_HEIGHT: f32 = 0.8;
const MIN_CHIP: f32 = 16.0;
const CHIP_WEIGHT: f32 = 500.0;
/// Room of the check mark in a chip, its center and size.
const CHIP_CHECK_ROOM: f32 = 18.0;
const CHIP_CHECK_CENTER: f32 = 6.0;
const CHIP_CHECK: f32 = 15.0;
/// The words of a selected chip give way to the check mark by half of this.
const CHIP_SHIFT: f32 = 16.0;

/// The outer radius of the star, its inner part and its growth during the change.
const STAR_RADIUS: f32 = 0.252;
const STAR_INNER: f32 = 0.51;
const STAR_GROWTH: f32 = 0.48;
const STAR_STROKE: f32 = 1.4;

/// Flow layout adapter. It delegates to the same renderers as the rectangle API.
#[derive(Clone, Copy)]
#[must_use]
pub struct Field {
    key: Id,
    width: Option<f32>,
    height: Option<f32>,
    fit: bool,
    style: Option<ControlStyle>,
}
impl Field {
    pub fn new(key: impl Hash + Debug) -> Self {
        Self {
            key: Id::unique(key),
            width: None,
            height: None,
            fit: false,
            style: None,
        }
    }
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }
    pub fn height(mut self, height: f32) -> Self {
        self.height = Some(height);
        self
    }
    /// Make a button as wide as its label. For several buttons in `ui.horizontal`.
    pub fn fit(mut self) -> Self {
        self.fit = true;
        self
    }
    pub fn style(mut self, style: ControlStyle) -> Self {
        self.style = Some(style);
        self
    }

    fn bind(self, ui: &mut Ui) -> Control {
        let t = Tokens::current(ui);
        let area = reserve(ui, self.width, self.height.unwrap_or(t.height));
        Control::new(self.key, area).style(self.style.unwrap_or_else(|| t.control_style()))
    }
    pub fn checkbox<'a>(self, label: &'a str, value: &'a mut bool) -> impl Widget + 'a {
        move |ui: &mut Ui| self.bind(ui).checkbox(ui, label, value)
    }
    pub fn radio<'a, T: PartialEq + 'a>(
        self,
        label: &'a str,
        selected: &'a mut T,
        value: T,
    ) -> impl Widget + 'a {
        move |ui: &mut Ui| self.bind(ui).radio(ui, label, selected, value)
    }
    pub fn slider<'a>(
        self,
        label: &'a str,
        value: &'a mut f32,
        range: RangeInclusive<f32>,
        step: f32,
    ) -> impl Widget + 'a {
        move |ui: &mut Ui| self.bind(ui).slider(ui, label, value, range, step)
    }
    pub fn input<'a>(
        self,
        hint: &'a str,
        value: &'a mut String,
        password: bool,
    ) -> impl Widget + 'a {
        move |ui: &mut Ui| {
            let t = Tokens::current(ui);
            let mut style = self.style.unwrap_or_else(|| t.control_style());
            style.fill = style.fill.or(Some(t.surface));
            self.style(style)
                .bind(ui)
                .text_field(ui, hint, value, password)
        }
    }
    pub fn button(self, label: &str, kind: Kind) -> impl Widget + '_ {
        move |ui: &mut Ui| {
            let t = Tokens::current(ui);
            let s = self.style.unwrap_or_else(|| t.control_style());
            let words = || {
                let label = text(label).size(s.size).weight(BUTTON_WEIGHT);
                label.width(f32::INFINITY).measure(ui.painter()).x
            };
            let width = if self.fit {
                Some((words() + 2.0 * BUTTON_PADDING).ceil())
            } else {
                self.width
            };
            let area = reserve(ui, width, self.height.unwrap_or(t.height));
            let (fill, ink) = match kind {
                Kind::Main => (s.accent.unwrap_or(t.accent), t.background),
                Kind::Alt => (t.surface, s.ink.unwrap_or(t.ink)),
                Kind::Off => (t.surface, t.muted),
            };
            let style = ButtonStyle {
                fill: Some(s.fill.unwrap_or(fill)),
                ink: Some(ink),
                radius: Some(s.radius),
                size: Some(s.size),
                ..Default::default()
            };
            button_with_id(ui, self.key, area, label, kind, &style)
        }
    }
}

/// A searchable input. Escape clears a focused, non-empty query.
#[must_use]
pub struct Search<'a> {
    key: Id,
    value: &'a mut String,
    hint: &'a str,
    clear: &'a str,
    width: Option<f32>,
}
impl<'a> Search<'a> {
    pub fn new(key: impl Hash + Debug, value: &'a mut String, hint: &'a str) -> Self {
        Self {
            key: Id::unique(key),
            value,
            hint,
            clear: "Clear search",
            width: None,
        }
    }
    pub fn clear_label(mut self, label: &'a str) -> Self {
        self.clear = label;
        self
    }
    pub fn width(mut self, n: f32) -> Self {
        self.width = Some(n);
        self
    }
}
impl Widget for Search<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let t = Tokens::current(ui);
        let r = reserve(ui, self.width, t.height);
        let id = ui.make_persistent_id(("search", self.key));
        let p = ui.painter().with_clip_rect(r.intersect(ui.clip_rect()));
        p.rect_filled(r, t.radius, t.surface);
        let side = r.height().min(r.width() * SEARCH_SIDE_SHARE);
        let center = r.left_center() + vec2(side * LENS_CENTER, -1.0);
        let scale = (side / LENS_GRID).min(LENS_MAX_SCALE);
        let stroke = Stroke::new(LENS_STROKE * scale, t.muted);
        p.circle_stroke(center, LENS_RADIUS * scale, stroke);
        p.line_segment(
            [
                center + egui::Vec2::splat(LENS_HANDLE[0]) * scale,
                center + egui::Vec2::splat(LENS_HANDLE[1]) * scale,
            ],
            stroke,
        );
        let mut inner = r.shrink2(vec2(side, 1.0));
        inner.min.x -= side * SEARCH_OVERLAP;
        if !ui.is_enabled() {
            ui.memory_mut(|m| m.surrender_focus(id));
        }
        let editor = egui::TextEdit::singleline(self.value)
            .id(id)
            .interactive(ui.is_enabled())
            .font(egui::FontId::new(
                t.font_size,
                crate::Theme::current(ui.ctx()).family,
            ))
            .text_color(t.ink)
            .frame(egui::Frame::NONE)
            .align(Align2::LEFT_CENTER)
            .desired_width(inner.width())
            .min_size(inner.size());
        let mut result = ui.place(inner, editor);
        if self.value.is_empty() {
            text(self.hint)
                .size(t.font_size)
                .color(t.muted)
                .width((inner.width() - 3.0).max(0.0))
                .at(
                    &p,
                    inner.left_center() + vec2(2.0, 0.0),
                    Align2::LEFT_CENTER,
                );
        }
        ui.ctx()
            .accesskit_node_builder(result.id, |node| node.set_label(self.hint));
        if ui
            .interact(
                r.with_max_x(inner.left()),
                id.with("lens"),
                egui::Sense::CLICK,
            )
            .clicked()
        {
            result.request_focus();
        }
        let mut cleared = false;
        if !self.value.is_empty() && ui.is_enabled() {
            let button = press(ui, id.with("clear"), r.with_min_x(r.right() - side), true);
            button.widget_info(|| WidgetInfo::labeled(Role::Button, true, self.clear));
            icon(
                &p,
                Icon::Close,
                button.rect.center(),
                side.min(CLEAR_ICON),
                if button.hovered() || button.has_focus() {
                    t.accent
                } else {
                    t.muted
                },
            );
            focus(ui, &button, t.radius);
            cleared = button.clicked()
                || ((result.has_focus() || result.lost_focus())
                    && ui.input_mut(|input| input.consume_key(egui::Modifiers::NONE, Key::Escape)));
            button.on_hover_text(self.clear);
        }
        if cleared {
            self.value.clear();
            result.request_focus();
            result.mark_changed();
        }
        if result.has_focus() {
            p.rect_stroke(
                r,
                t.radius,
                Stroke::new(SEARCH_OUTLINE, t.accent),
                StrokeKind::Inside,
            );
        }
        result.rect = r;
        result
    }
}

/// Toggle a filter without losing the underlying selection.
#[must_use]
pub struct Chip<'a> {
    key: Id,
    label: &'a str,
    selected: &'a mut bool,
    width: Option<f32>,
}
impl<'a> Chip<'a> {
    pub fn new(key: impl Hash + Debug, label: &'a str, selected: &'a mut bool) -> Self {
        Self {
            key: Id::unique(key),
            label,
            selected,
            width: None,
        }
    }
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }
}
impl Widget for Chip<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let t = Tokens::current(ui);
        let h = (t.height * CHIP_HEIGHT).max(MIN_CHIP);
        let width = self.width.unwrap_or_else(|| {
            ui.painter()
                .layout_no_wrap(
                    self.label.to_owned(),
                    egui::FontId::new(t.font_size, crate::Theme::current(ui.ctx()).family),
                    t.ink,
                )
                .size()
                .x
                + 2.0 * t.gap
                + CHIP_CHECK_ROOM
        });
        let area = reserve(ui, Some(width), h);
        let mut response = press(ui, ui.make_persistent_id(("chip", self.key)), area, true);
        if response.clicked() {
            *self.selected = !*self.selected;
            response.mark_changed();
        }
        let on = *self.selected;
        response
            .widget_info(|| WidgetInfo::selected(Role::CheckBox, ui.is_enabled(), on, self.label));
        let p = ui.painter().with_clip_rect(area.intersect(ui.clip_rect()));
        let radius = t.radius.saturating_sub(SEGMENT_INSET);
        let ink = if on { t.background } else { t.ink };
        crate::plate(ui, &response, radius, if on { t.accent } else { t.border });
        if on {
            icon(
                &p,
                Icon::Check,
                area.left_center() + vec2(t.gap + CHIP_CHECK_CENTER, 0.0),
                CHIP_CHECK,
                ink,
            );
        }
        text(self.label)
            .size(t.font_size)
            .weight(CHIP_WEIGHT)
            .color(ink)
            .width((area.width() - t.gap * 2.0 - if on { CHIP_SHIFT } else { 0.0 }).max(0.0))
            .at(
                &p,
                area.center() + vec2(if on { CHIP_SHIFT / 2.0 } else { 0.0 }, 0.0),
                Align2::CENTER_CENTER,
            );
        response
    }
}

/// A toggle with a stable key. The accessible name is supplied by the host.
#[must_use]
pub struct Favorite<'a> {
    key: Id,
    name: &'a str,
    value: &'a mut bool,
    color: Option<egui::Color32>,
}
impl<'a> Favorite<'a> {
    pub fn new(key: impl Hash + Debug, name: &'a str, value: &'a mut bool) -> Self {
        Self {
            key: Id::unique(key),
            name,
            value,
            color: None,
        }
    }
    pub fn color(mut self, c: egui::Color32) -> Self {
        self.color = Some(c);
        self
    }
}
impl Widget for Favorite<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let t = Tokens::current(ui);
        let side = t.height.min(ui.available_width()).max(1.0);
        let r = reserve(ui, Some(side), side);
        let mut response = press(ui, ui.make_persistent_id(("favorite", self.key)), r, true);
        if response.clicked() {
            *self.value = !*self.value;
            response.mark_changed();
        }
        response.widget_info(|| {
            WidgetInfo::selected(Role::CheckBox, ui.is_enabled(), *self.value, self.name)
        });
        let animated = crate::Effects::current(ui.ctx()).toggle.toggle(
            ui.ctx(),
            response.id,
            *self.value,
            crate::Theme::current(ui.ctx()).motion.toggle,
        );
        let normal = if response.hovered() { t.ink } else { t.muted };
        let color = normal.lerp_to_gamma(
            self.color
                .unwrap_or_else(|| super::DetailPalette::current(ui.ctx()).favorite(t)),
            animated,
        );
        let radius = side * STAR_RADIUS * (1.0 + animated * (1.0 - animated) * STAR_GROWTH);
        let points = (0..10)
            .map(|i| {
                let angle = std::f32::consts::PI * (i as f32 / 5.0 - 0.5);
                r.center()
                    + egui::Vec2::angled(angle) * radius * if i % 2 == 0 { 1.0 } else { STAR_INNER }
            })
            .collect::<Vec<_>>();
        let p = ui.painter();
        if animated > 0.0 {
            let mut mesh = egui::Mesh::default();
            let c = color.gamma_multiply(animated);
            mesh.colored_vertex(r.center(), c);
            for (i, &point) in points.iter().enumerate() {
                mesh.colored_vertex(point, c);
                mesh.add_triangle(0, i as u32 + 1, (i as u32 + 1) % 10 + 1);
            }
            p.add(egui::Shape::mesh(mesh));
        }
        p.add(egui::Shape::closed_line(
            points,
            Stroke::new(STAR_STROKE, color),
        ));
        focus(ui, &response, t.radius);
        response.on_hover_text(self.name)
    }
}
