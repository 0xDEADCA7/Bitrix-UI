use crate::paint::{SEGMENT_INSET, focus, focus_rect, plate, segment_focus, segment_label};
use crate::tokens::{SEGMENT_FONT, SEGMENT_HEIGHT, SEGMENT_RADIUS, Tokens};
use crate::{ButtonStyle, Effects, Icon, Theme, icon, input::selection, text};
use egui::{
    Align2, Color32, CornerRadius, Pos2, Rect, Response, Role, Sense, Ui, WidgetInfo, vec2,
};
/// A button higher than this is the action of a screen.
const LARGE_BUTTON: f32 = 50.0;
/// Radius and text size of a large and of an ordinary button.
const LARGE: (u8, f32) = (20, 16.0);
const ORDINARY: (u8, f32) = (17, 15.0);
const BUTTON_WEIGHT: f32 = 600.0;
/// Space for the edges on both sides of a label.
const BUTTON_MARGIN: f32 = 16.0;
const ICON_SIZE: f32 = 20.0;
/// An icon button on the background of the window, and one with its own fill.
const BARE_ICON_RADIUS: u8 = 12;
const FILLED_ICON_RADIUS: u8 = 13;
const ROW_RADIUS: u8 = 20;
const SWITCH: egui::Vec2 = vec2(44.0, 28.0);
/// How far the clickable area of a switch goes beyond it.
const SWITCH_PADDING: f32 = 8.0;
/// Space kept around a control that scrolls into view with the focus.
const SCROLL_MARGIN: f32 = 24.0;

pub fn hit(
    ui: &Ui,
    key: impl std::hash::Hash + std::fmt::Debug,
    r: Rect,
    label: &str,
    on: bool,
) -> Response {
    let sense = if on { Sense::click() } else { Sense::hover() };
    let resp = ui.interact(r, ui.make_persistent_id(("bx", key)), sense);
    resp.widget_info(|| WidgetInfo::labeled(Role::Button, on && ui.is_enabled(), label));
    if on {
        resp.on_hover_cursor(egui::CursorIcon::PointingHand)
    } else {
        resp
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum Kind {
    Main,
    Alt,
    Off,
}

pub fn button(ui: &Ui, r: Rect, label: &str, kind: Kind) -> bool {
    styled_button(ui, r, label, kind, &ButtonStyle::default())
}

/// Per-widget overrides take precedence over the style for this kind.
pub fn styled_button(ui: &Ui, r: Rect, label: &str, kind: Kind, style: &ButtonStyle) -> bool {
    button_with_id(ui, label, r, label, kind, style).clicked()
}

/// Stable identity for repeated rows, changing labels and localization.
pub fn button_with_id(
    ui: &Ui,
    key: impl std::hash::Hash + std::fmt::Debug,
    r: Rect,
    label: &str,
    kind: Kind,
    style: &ButtonStyle,
) -> Response {
    let resp = hit(ui, ("btn", key), r, label, kind != Kind::Off);
    let theme = Theme::current(ui.ctx());
    let t = Tokens::from_theme(&crate::Theme::current(ui.ctx()));
    let (base, fill, ink) = match kind {
        Kind::Main => (&theme.primary, t.accent, t.background),
        Kind::Alt => (&theme.secondary, t.surface, t.ink),
        Kind::Off => (&theme.disabled, t.surface, t.muted),
    };
    let (default_radius, size) = if r.height() > LARGE_BUTTON {
        LARGE
    } else {
        ORDINARY
    };
    let radius = style.radius.or(base.radius).unwrap_or(default_radius);
    plate(ui, &resp, radius, style.fill.or(base.fill).unwrap_or(fill));
    text(label)
        .size(style.size.or(base.size).unwrap_or(size))
        .weight(style.weight.or(base.weight).unwrap_or(BUTTON_WEIGHT))
        .family(
            style
                .family
                .clone()
                .or_else(|| base.family.clone())
                .unwrap_or(theme.family),
        )
        .color(style.ink.or(base.ink).unwrap_or(ink))
        .width((r.width() - BUTTON_MARGIN).max(0.0))
        .at(ui.painter(), r.center(), Align2::CENTER_CENTER);
    resp
}

pub fn icon_button(ui: &Ui, r: Rect, i: Icon, label: &str, fill: Color32, ink: Color32) -> bool {
    icon_button_with_id(ui, label, r, i, label, fill, ink).clicked()
}

/// Returns the whole response, so that a [`Menu`](crate::Menu) can be attached to the button.
pub fn icon_button_with_id(
    ui: &Ui,
    key: impl std::hash::Hash + std::fmt::Debug,
    r: Rect,
    i: Icon,
    label: &str,
    fill: Color32,
    ink: Color32,
) -> Response {
    let tokens = Tokens::from_theme(&crate::Theme::current(ui.ctx()));
    let resp = hit(ui, ("icon", key), r, label, true);
    if fill == tokens.background {
        let effects = Effects::current(ui.ctx());
        let t = effects.hover.toggle(
            ui.ctx(),
            resp.id.with("hover"),
            resp.hovered(),
            Theme::current(ui.ctx()).motion.hover,
        );
        ui.painter().rect_filled(
            r,
            CornerRadius::same(BARE_ICON_RADIUS),
            tokens.background.lerp_to_gamma(tokens.border, t),
        );
        icon(
            ui.painter(),
            i,
            r.center(),
            ICON_SIZE,
            ink.lerp_to_gamma(tokens.ink, t),
        );
        focus(ui, &resp, BARE_ICON_RADIUS);
    } else {
        plate(ui, &resp, FILLED_ICON_RADIUS, fill);
        icon(ui.painter(), i, r.center(), ICON_SIZE, ink);
    }
    resp.on_hover_text(label)
}

/// Тонкая полоса у края, которая видна сразу: понятно, что ниже есть ещё.
pub fn scroll_style(ui: &mut Ui) {
    let s = ui.style_mut();
    s.spacing.item_spacing = vec2(0.0, 0.0);
    s.spacing.scroll = egui::style::ScrollStyle {
        floating: true,
        bar_width: 6.0,
        floating_width: 4.0,
        floating_allocated_width: 0.0,
        bar_outer_margin: 2.0,
        foreground_color: true,
        dormant_background_opacity: 0.0,
        active_background_opacity: 0.0,
        interact_background_opacity: 0.0,
        dormant_handle_opacity: 0.35,
        active_handle_opacity: 0.5,
        interact_handle_opacity: 0.8,
        ..s.spacing.scroll
    };
}

pub fn row(ui: &Ui, r: Rect) {
    let fill = Tokens::from_theme(&crate::Theme::current(ui.ctx())).surface;
    ui.painter()
        .rect_filled(r, CornerRadius::same(ROW_RADIUS), fill);
}

pub fn switch(ui: &Ui, right_center: Pos2, on: &mut bool, label: &str) -> bool {
    let r = Align2::RIGHT_CENTER.anchor_size(right_center, SWITCH);
    switch_in(
        ui,
        label,
        r,
        on,
        label,
        SwitchStyle {
            hit_padding: SWITCH_PADDING,
            ..Default::default()
        },
    )
    .changed()
}

#[derive(Clone, Copy, Debug)]
pub struct SwitchStyle {
    pub padding: f32,
    pub hit_padding: f32,
    pub radius: u8,
    pub knob_radius: u8,
    pub active: Option<Color32>,
    pub inactive: Option<Color32>,
    pub duration: Option<f32>,
    pub easing: Option<crate::Easing>,
}
impl Default for SwitchStyle {
    fn default() -> Self {
        Self {
            padding: 4.0,
            hit_padding: 0.0,
            radius: 10,
            knob_radius: 7,
            active: None,
            inactive: None,
            duration: None,
            easing: None,
        }
    }
}
pub fn switch_in(
    ui: &Ui,
    key: impl std::hash::Hash + std::fmt::Debug,
    r: Rect,
    on: &mut bool,
    label: &str,
    style: SwitchStyle,
) -> Response {
    let tokens = Tokens::from_theme(&crate::Theme::current(ui.ctx()));
    let resp = ui.interact(
        r.expand(style.hit_padding.max(0.0)),
        ui.make_persistent_id(("sw", key)),
        Sense::click(),
    );
    let mut resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
    if resp.clicked() {
        *on = !*on;
        resp.mark_changed();
    }
    resp.widget_info(|| WidgetInfo::selected(Role::Switch, ui.is_enabled(), *on, label));
    let seconds = crate::theme::duration(Theme::current(ui.ctx()).motion.toggle, style.duration);
    let t = style
        .easing
        .unwrap_or_else(|| Effects::current(ui.ctx()).toggle)
        .toggle(ui.ctx(), resp.id, *on, seconds);
    let p = ui.painter();
    p.rect_filled(
        r,
        style.radius,
        style
            .inactive
            .unwrap_or(tokens.border)
            .lerp_to_gamma(style.active.unwrap_or(tokens.accent), t),
    );
    let side = r.width().min(r.height()).max(0.0);
    let size = (side - 2.0 * style.padding.max(0.0)).max(0.0);
    let center = r.left_center() + vec2(side * 0.5 + (r.width() - side) * t, 0.0);
    let knob = Rect::from_center_size(center, vec2(size, size));
    p.rect_filled(
        knob,
        style.knob_radius,
        tokens.muted.lerp_to_gamma(tokens.background, t),
    );
    // Клавиша Tab может увести за край прокрутки.
    if resp.gained_focus() && !ui.clip_rect().contains_rect(r) {
        ui.scroll_to_rect(r.expand(SCROLL_MARGIN), None);
    }
    focus_rect(ui, &resp, r, style.radius);
    resp
}

/// Выбор одного из двух. `on` — выбран правый.
pub fn choice(
    ui: &Ui,
    right_center: Pos2,
    on: &mut bool,
    title: &str,
    options: [&str; 2],
    widths: [f32; 2],
) -> bool {
    let tokens = Tokens::from_theme(&crate::Theme::current(ui.ctx()));
    let pad = SEGMENT_INSET as f32;
    let (w, h) = (widths[0] + widths[1] + pad * 2.0, SEGMENT_HEIGHT);
    let r = Rect::from_min_size(right_center - vec2(w, h / 2.0), vec2(w, h));
    let left = Rect::from_min_size(r.min + vec2(pad, pad), vec2(widths[0], h - pad * 2.0));
    let right = Rect::from_min_size(left.right_top(), vec2(widths[1], h - pad * 2.0));
    let id = ui.make_persistent_id(("choice", title));
    let cells = [(0_usize, left), (1, right)].map(|(i, r)| {
        ui.interact(r, id.with(i), Sense::click())
            .on_hover_cursor(egui::CursorIcon::PointingHand)
    });
    let old = *on;
    if let Some(index) = selection(ui, &cells) {
        *on = index == 1;
    }
    let p = ui.painter();
    p.rect_filled(r, CornerRadius::same(SEGMENT_RADIUS), tokens.border);
    let t = Effects::current(ui.ctx()).toggle.toggle(
        ui.ctx(),
        id,
        *on,
        Theme::current(ui.ctx()).motion.toggle,
    );
    let knob = Rect::from_min_max(left.min.lerp(right.min, t), left.max.lerp(right.max, t));
    p.rect_filled(
        knob,
        CornerRadius::same(SEGMENT_RADIUS - SEGMENT_INSET),
        tokens.accent,
    );
    for (i, (resp, name)) in cells.iter().zip(options).enumerate() {
        let picked = *on == (i == 1);
        let cell = resp.rect;
        resp.widget_info(|| WidgetInfo::selected(Role::RadioButton, ui.is_enabled(), picked, name));
        let near = if i == 1 { t } else { 1.0 - t };
        let idle = if resp.hovered() {
            tokens.ink
        } else {
            tokens.muted
        };
        segment_label(
            name,
            SEGMENT_FONT,
            cell.width(),
            idle,
            tokens.background,
            near,
        )
        .at(p, cell.center(), Align2::CENTER_CENTER);
        // Клавиша Tab может увести за край прокрутки.
        if resp.gained_focus() && !ui.clip_rect().contains_rect(r) {
            ui.scroll_to_rect(r.expand(SCROLL_MARGIN), None);
        }
        segment_focus(ui, resp, SEGMENT_RADIUS - SEGMENT_INSET);
    }
    old != *on
}
