use crate::{ButtonStyle, Effects, Icon, Theme, icon, text};
use egui::{
    Align2, Color32, CornerRadius, Pos2, Rect, Response, Role, Sense, Stroke, StrokeKind, Ui,
    WidgetInfo, vec2,
};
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
                    .unwrap_or_else(|| Theme::current(ui.ctx()).text),
            ),
            StrokeKind::Middle,
        );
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
    let t = Theme::current(ui.ctx());
    let (base, fill, ink) = match kind {
        Kind::Main => (&t.primary, t.text, t.background),
        Kind::Alt => (&t.secondary, t.surface, t.text),
        Kind::Off => (&t.disabled, t.surface, t.muted),
    };
    let large = r.height() > 50.0;
    let radius = style
        .radius
        .or(base.radius)
        .unwrap_or(if large { 20 } else { 17 });
    plate(ui, &resp, radius, style.fill.or(base.fill).unwrap_or(fill));
    text(label)
        .size(
            style
                .size
                .or(base.size)
                .unwrap_or(if large { 16.0 } else { 15.0 }),
        )
        .weight(style.weight.or(base.weight).unwrap_or(600.0))
        .family(
            style
                .family
                .clone()
                .or_else(|| base.family.clone())
                .unwrap_or(t.family),
        )
        .color(style.ink.or(base.ink).unwrap_or(ink))
        .width((r.width() - 16.0).max(0.0))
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
    let theme = Theme::current(ui.ctx());
    let resp = hit(ui, ("icon", key), r, label, true);
    if fill == theme.background {
        let effects = Effects::current(ui.ctx());
        let t = effects.hover.toggle(
            ui.ctx(),
            resp.id.with("hover"),
            resp.hovered(),
            theme.motion.hover,
        );
        ui.painter().rect_filled(
            r,
            CornerRadius::same(12),
            theme.background.lerp_to_gamma(theme.raised, t),
        );
        icon(
            ui.painter(),
            i,
            r.center(),
            20.0,
            ink.lerp_to_gamma(theme.text, t),
        );
        focus(ui, &resp, 12);
    } else {
        plate(ui, &resp, 13, fill);
        icon(ui.painter(), i, r.center(), 20.0, ink);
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
    let theme = Theme::current(ui.ctx());
    ui.painter()
        .rect_filled(r, CornerRadius::same(20), theme.surface);
}

pub fn switch(ui: &Ui, right_center: Pos2, on: &mut bool, label: &str) -> bool {
    let r = Rect::from_min_size(right_center - vec2(44.0, 14.0), vec2(44.0, 28.0));
    switch_in(
        ui,
        label,
        r,
        on,
        label,
        SwitchStyle {
            hit_padding: 8.0,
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
    let theme = Theme::current(ui.ctx());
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
    let seconds = crate::theme::duration(theme.motion.toggle, style.duration);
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
            .unwrap_or(theme.raised)
            .lerp_to_gamma(style.active.unwrap_or(theme.text), t),
    );
    let side = r.width().min(r.height()).max(0.0);
    let size = (side - 2.0 * style.padding.max(0.0)).max(0.0);
    let center = r.left_center() + vec2(side * 0.5 + (r.width() - side) * t, 0.0);
    let knob = Rect::from_center_size(center, vec2(size, size));
    p.rect_filled(
        knob,
        style.knob_radius,
        theme.muted.lerp_to_gamma(theme.background, t),
    );
    // Клавиша Tab может увести за край прокрутки.
    if resp.gained_focus() && !ui.clip_rect().contains_rect(r) {
        ui.scroll_to_rect(r.expand(24.0), None);
    }
    focus_rect(ui, &resp, r, style.radius);
    resp
}

// The same compact selector is used by Settings and by layout-aware tabs.
pub(crate) const SEGMENT_HEIGHT: f32 = 38.0;
pub(crate) const SEGMENT_INSET: u8 = 3;
pub(crate) const SEGMENT_RADIUS: u8 = 14;
pub(crate) const SEGMENT_FONT: f32 = 14.0;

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

/// Выбор одного из двух. `on` — выбран правый.
pub fn choice(
    ui: &Ui,
    right_center: Pos2,
    on: &mut bool,
    title: &str,
    options: [&str; 2],
    widths: [f32; 2],
) -> bool {
    let theme = Theme::current(ui.ctx());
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
    if let Some(index) = crate::selection(ui, &cells) {
        *on = index == 1;
    }
    let p = ui.painter();
    p.rect_filled(r, CornerRadius::same(SEGMENT_RADIUS), theme.raised);
    let t = Effects::current(ui.ctx())
        .toggle
        .toggle(ui.ctx(), id, *on, theme.motion.toggle);
    let knob = Rect::from_min_max(left.min.lerp(right.min, t), left.max.lerp(right.max, t));
    p.rect_filled(
        knob,
        CornerRadius::same(SEGMENT_RADIUS - SEGMENT_INSET),
        theme.text,
    );
    for (i, (resp, name)) in cells.iter().zip(options).enumerate() {
        let picked = *on == (i == 1);
        let cell = resp.rect;
        resp.widget_info(|| WidgetInfo::selected(Role::RadioButton, ui.is_enabled(), picked, name));
        let near = if i == 1 { t } else { 1.0 - t };
        let idle = if resp.hovered() {
            theme.text
        } else {
            theme.muted
        };
        segment_label(
            name,
            SEGMENT_FONT,
            cell.width(),
            idle,
            theme.background,
            near,
        )
        .at(p, cell.center(), Align2::CENTER_CENTER);
        // Клавиша Tab может увести за край прокрутки.
        if resp.gained_focus() && !ui.clip_rect().contains_rect(r) {
            ui.scroll_to_rect(r.expand(24.0), None);
        }
        segment_focus(ui, resp, SEGMENT_RADIUS - SEGMENT_INSET);
    }
    old != *on
}
