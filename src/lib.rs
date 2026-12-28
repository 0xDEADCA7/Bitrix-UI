//! Dark, minimal egui components for Rust desktop apps.
//!
//! Call [`fonts`] once at startup, then draw widgets such as [`button`], [`switch`] and
//! [`dropdown`] each frame. Colors, typography and timings come from the current [`Theme`].
//!
//! See the [integration guide](https://github.com/0xDEADCA7/Bitrix-UI/blob/main/GUIDE.md) for
//! layout, custom fonts and motion.

mod dropdown;
mod theme;
pub use dropdown::dropdown;
use std::sync::Arc;
pub use theme::{ButtonStyle, Motion, Theme, transition};

use egui::{
    self, Align2, Color32, CornerRadius, FontFamily, FontId, Id, Painter, Pos2, Rect, Response,
    Role, Sense, Shape, Stroke, StrokeKind, Ui, WidgetInfo,
    epaint::text::{LayoutJob, TextFormat, TextWrapping, VariationCoords},
    pos2, vec2,
};

pub const BG: Color32 = Color32::from_rgb(10, 10, 10);
pub const SURFACE: Color32 = Color32::from_rgb(22, 22, 22);
pub const RAISED: Color32 = Color32::from_rgb(38, 38, 38);
pub const TEXT: Color32 = Color32::from_rgb(244, 244, 244);
pub const MUTED: Color32 = Color32::from_rgb(154, 154, 154);
pub const BAD: Color32 = Color32::from_rgb(255, 138, 117);

pub const W: f32 = 440.0;
pub const H: f32 = 692.0;
pub const X: f32 = 24.0;
pub const FULL: f32 = 392.0;

pub fn fonts(ctx: &egui::Context) {
    let mut f = egui::FontDefinitions::default();
    if let shadcn_egui_core::FontSource::Variable { data, .. } =
        &shadcn_egui_font_geist::FONT.source
    {
        f.font_data
            .insert("geist".into(), Arc::new(egui::FontData::from_static(data)));
        f.families
            .entry(FontFamily::Proportional)
            .or_default()
            .insert(0, "geist".into());
    }
    ctx.set_fonts(f);
}

pub fn rect(x: f32, y: f32, w: f32, h: f32) -> Rect {
    Rect::from_min_size(pos2(x, y), vec2(w, h))
}

/// Большой квадрат, вокруг которого построен каждый экран.
pub fn square() -> Rect {
    rect(X, 56.0, FULL, FULL)
}

pub struct Text<'a> {
    pub s: &'a str,
    pub size: f32,
    pub weight: f32,
    pub color: Option<Color32>,
    pub family: Option<FontFamily>,
    pub width: f32,
    pub rows: usize,
}

pub fn text(s: &str) -> Text<'_> {
    Text {
        s,
        size: 15.0,
        weight: 400.0,
        color: None,
        family: None,
        width: FULL,
        rows: 1,
    }
}

impl Text<'_> {
    pub fn family(mut self, v: FontFamily) -> Self {
        self.family = Some(v);
        self
    }
    pub fn size(mut self, v: f32) -> Self {
        self.size = v;
        self
    }
    pub fn weight(mut self, v: f32) -> Self {
        self.weight = v;
        self
    }
    pub fn color(mut self, v: Color32) -> Self {
        self.color = Some(v);
        self
    }
    pub fn width(mut self, v: f32) -> Self {
        self.width = v;
        self
    }
    pub fn rows(mut self, v: usize) -> Self {
        self.rows = v;
        self
    }
    pub fn at(self, p: &Painter, pos: Pos2, align: Align2) -> Rect {
        let theme = Theme::current(p.ctx());
        let color = self.color.unwrap_or(theme.text);
        let tight = if self.size >= 100.0 {
            -0.05
        } else if self.size >= 28.0 {
            -0.03
        } else {
            0.0
        };
        let mut job = LayoutJob::single_section(
            self.s.to_owned(),
            TextFormat {
                font_id: FontId::new(self.size, self.family.unwrap_or(theme.family)),
                color,
                extra_letter_spacing: self.size * tight,
                line_height: Some((self.size * 1.3).round()),
                coords: VariationCoords::new([(b"wght", self.weight)]),
                ..Default::default()
            },
        );
        job.wrap = TextWrapping {
            max_width: self.width,
            max_rows: self.rows,
            break_anywhere: self.rows == 1,
            overflow_character: Some('…'),
        };
        job.halign = align.x();
        let g = p.layout_job(job);
        let r = align.anchor_size(pos, g.size());
        // При выравнивании строк galley отсчитывается от точки привязки.
        p.galley(pos2(pos.x, r.top()), g, color);
        r
    }
}

// ------------------------------------------------------------------ иконки

#[derive(Clone, Copy, PartialEq)]
pub enum Icon {
    P2p,
    Lan,
    Torrent,
    Tor,
    Ngrok,
    Plus,
    Close,
    Minimize,
    Settings,
    Copy,
    Check,
    Back,
    Image,
    Paste,
    Folder,
    People,
    Lock,
}

/// Рисует иконку на сетке 24×24.
pub fn icon(p: &Painter, i: Icon, center: Pos2, size: f32, color: Color32) {
    let k = size / 24.0;
    let at = |x: f32, y: f32| center + vec2(x - 12.0, y - 12.0) * k;
    let stroke = Stroke::new(1.75 * k.min(2.0), color);
    let sq = |x: f32, y: f32, w: f32, h: f32, r: f32, fill: bool| {
        let b = Rect::from_min_max(at(x, y), at(x + w, y + h));
        let r = CornerRadius::same((r * k).round() as u8);
        if fill {
            p.rect_filled(b, r, color);
        } else {
            p.rect_stroke(b, r, stroke, StrokeKind::Middle);
        }
    };
    let line = |pts: &[(f32, f32)]| {
        let v: Vec<Pos2> = pts.iter().map(|&(x, y)| at(x, y)).collect();
        // Скруглённые концы, как в макете.
        for e in [v[0], v[v.len() - 1]] {
            p.circle_filled(e, stroke.width / 2.0, color);
        }
        p.add(Shape::line(v, stroke));
    };
    match i {
        Icon::P2p => {
            sq(3.0, 13.0, 8.0, 8.0, 2.5, false);
            sq(13.0, 3.0, 8.0, 8.0, 2.5, false);
            line(&[(10.4, 13.6), (13.6, 10.4)]);
        }
        Icon::Lan => {
            sq(9.0, 3.0, 6.0, 6.0, 2.0, false);
            sq(3.0, 15.0, 6.0, 6.0, 2.0, false);
            sq(15.0, 15.0, 6.0, 6.0, 2.0, false);
            line(&[(12.0, 9.0), (12.0, 12.0)]);
            line(&[(6.0, 15.0), (6.0, 12.0), (18.0, 12.0), (18.0, 15.0)]);
        }
        Icon::Torrent => {
            sq(3.0, 3.0, 8.0, 8.0, 2.5, false);
            sq(13.0, 3.0, 8.0, 8.0, 2.5, false);
            sq(3.0, 13.0, 8.0, 8.0, 2.5, false);
            sq(12.2, 12.2, 9.6, 9.6, 3.2, true);
        }
        Icon::Tor => {
            sq(3.0, 3.0, 18.0, 18.0, 6.0, false);
            sq(7.0, 7.0, 10.0, 10.0, 3.5, false);
            sq(10.4, 10.4, 3.2, 3.2, 1.2, true);
        }
        Icon::Ngrok => {
            for r in [8.0f32, 3.0] {
                let mut v = vec![(12.0 - r, 20.0)];
                v.extend((0..=16).map(|a| {
                    let a = std::f32::consts::PI * (1.0 + a as f32 / 16.0);
                    (12.0 + r * a.cos(), 12.0 + r * a.sin())
                }));
                v.push((12.0 + r, 20.0));
                line(&v);
            }
        }
        Icon::Plus => {
            line(&[(12.0, 5.0), (12.0, 19.0)]);
            line(&[(5.0, 12.0), (19.0, 12.0)]);
        }
        Icon::Close => {
            line(&[(7.0, 7.0), (17.0, 17.0)]);
            line(&[(17.0, 7.0), (7.0, 17.0)]);
        }
        Icon::Minimize => line(&[(7.0, 12.0), (17.0, 12.0)]),
        Icon::Settings => {
            line(&[(4.0, 8.0), (13.0, 8.0)]);
            line(&[(19.0, 8.0), (20.0, 8.0)]);
            line(&[(4.0, 16.0), (5.0, 16.0)]);
            line(&[(11.0, 16.0), (20.0, 16.0)]);
            sq(13.0, 5.0, 6.0, 6.0, 2.0, false);
            sq(5.0, 13.0, 6.0, 6.0, 2.0, false);
        }
        Icon::Copy => {
            sq(9.0, 9.0, 11.0, 11.0, 3.0, false);
            line(&[
                (5.5, 14.8),
                (4.4, 13.8),
                (4.0, 12.8),
                (4.0, 7.0),
                (4.9, 4.9),
                (7.0, 4.0),
                (13.0, 4.0),
                (14.4, 4.5),
                (15.0, 5.2),
            ]);
        }
        Icon::Check => line(&[(5.0, 12.5), (10.0, 17.5), (19.0, 7.0)]),
        Icon::Back => line(&[(14.0, 6.0), (8.0, 12.0), (14.0, 18.0)]),
        Icon::Image => {
            sq(3.0, 3.0, 18.0, 18.0, 5.0, false);
            line(&[
                (4.0, 17.0),
                (9.0, 12.0),
                (13.0, 16.0),
                (15.0, 14.0),
                (20.0, 19.0),
            ]);
            sq(14.5, 7.0, 2.0, 2.0, 1.0, true);
        }
        Icon::Paste => {
            sq(5.0, 5.0, 14.0, 16.0, 4.0, false);
            sq(9.0, 3.0, 6.0, 4.0, 1.5, true);
        }
        Icon::People => {
            sq(8.0, 4.0, 8.0, 8.0, 3.0, false);
            line(&[
                (4.0, 20.0),
                (4.0, 19.0),
                (4.9, 16.9),
                (7.0, 16.0),
                (17.0, 16.0),
                (19.1, 16.9),
                (20.0, 19.0),
                (20.0, 20.0),
            ]);
        }
        Icon::Lock => {
            sq(4.0, 11.0, 16.0, 10.0, 3.5, false);
            line(&[
                (8.0, 11.0),
                (8.0, 7.0),
                (8.9, 4.9),
                (11.0, 4.0),
                (13.0, 4.0),
                (15.1, 4.9),
                (16.0, 7.0),
                (16.0, 11.0),
            ]);
        }
        Icon::Folder => line(&[
            (3.0, 8.0),
            (3.9, 5.9),
            (6.0, 5.0),
            (9.0, 5.0),
            (11.0, 7.0),
            (18.0, 7.0),
            (20.1, 7.9),
            (21.0, 10.0),
            (21.0, 16.0),
            (20.1, 18.1),
            (18.0, 19.0),
            (6.0, 19.0),
            (3.9, 18.1),
            (3.0, 16.0),
            (3.0, 8.0),
        ]),
    }
}

pub fn mark(p: &Painter, r: Rect) {
    let theme = Theme::current(p.ctx());
    let k = r.width() / 22.0;
    p.rect_filled(r, CornerRadius::same((7.0 * k) as u8), theme.text);
    let dot = Rect::from_min_size(r.min + vec2(11.0, 5.0) * k, vec2(6.0, 6.0) * k);
    p.rect_filled(dot, CornerRadius::same((2.0 * k) as u8), theme.background);
}

// ---------------------------------------------------------------- элементы

pub fn hit(
    ui: &Ui,
    key: impl std::hash::Hash + std::fmt::Debug,
    r: Rect,
    label: &str,
    on: bool,
) -> Response {
    let sense = if on { Sense::click() } else { Sense::hover() };
    let resp = ui.interact(r, Id::unique(("bx", key)), sense);
    let name = label.to_owned();
    resp.widget_info(move || WidgetInfo::labeled(Role::Button, on, &name));
    if on {
        resp.on_hover_cursor(egui::CursorIcon::PointingHand)
    } else {
        resp
    }
}

/// Фон с откликом на наведение, нажатие и фокус с клавиатуры.
pub fn plate(ui: &Ui, resp: &Response, radius: u8, fill: Color32) {
    let t = ui.ctx().animate_bool_with_time(
        resp.id.with("hover"),
        resp.hovered() || resp.has_focus(),
        Theme::current(ui.ctx()).motion.hover,
    );
    let light = fill.intensity() > 0.5;
    let to = if light {
        Color32::WHITE
    } else {
        fill.lerp_to_gamma(Color32::WHITE, 0.07)
    };
    let mut c = fill.lerp_to_gamma(to, t);
    if resp.is_pointer_button_down_on() {
        c = if light {
            Color32::from_gray(210)
        } else {
            fill.lerp_to_gamma(Color32::WHITE, 0.14)
        };
    }
    ui.painter()
        .rect_filled(resp.rect, CornerRadius::same(radius), c);
    focus(ui, resp, radius);
}

pub fn focus(ui: &Ui, resp: &Response, radius: u8) {
    let theme = Theme::current(ui.ctx());
    if resp.has_focus() {
        ui.painter().rect_stroke(
            resp.rect.expand(3.0),
            CornerRadius::same(radius.saturating_add(3)),
            Stroke::new(1.5, theme.text),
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
    let resp = hit(ui, ("btn", label), r, label, kind != Kind::Off);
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
    resp.clicked()
}

pub fn icon_button(ui: &Ui, r: Rect, i: Icon, label: &str, fill: Color32, ink: Color32) -> bool {
    let theme = Theme::current(ui.ctx());
    let resp = hit(ui, ("icon", label), r, label, true);
    if fill == theme.background {
        let t = ui.ctx().animate_bool_with_time(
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
    resp.on_hover_text(label).clicked()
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
    let theme = Theme::current(ui.ctx());
    let r = Rect::from_min_size(right_center - vec2(44.0, 14.0), vec2(44.0, 28.0));
    let resp = ui.interact(r.expand(8.0), Id::unique(("sw", label)), Sense::click());
    let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
    if resp.clicked() {
        *on = !*on;
    }
    let (state, name) = (*on, label.to_owned());
    resp.widget_info(move || WidgetInfo::selected(Role::Switch, true, state, &name));
    let t = ui
        .ctx()
        .animate_bool_with_time(resp.id, *on, theme.motion.toggle);
    let p = ui.painter();
    p.rect_filled(
        r,
        CornerRadius::same(10),
        theme.raised.lerp_to_gamma(theme.text, t),
    );
    let knob = Rect::from_min_size(r.min + vec2(4.0 + 16.0 * t, 4.0), vec2(20.0, 20.0));
    p.rect_filled(
        knob,
        CornerRadius::same(7),
        theme.muted.lerp_to_gamma(theme.background, t),
    );
    // Клавиша Tab может увести за край прокрутки.
    if resp.gained_focus() && !ui.clip_rect().contains_rect(r) {
        ui.scroll_to_rect(r.expand(24.0), None);
    }
    if resp.has_focus() {
        p.rect_stroke(
            r.expand(3.0),
            CornerRadius::same(13),
            Stroke::new(1.5, theme.text),
            StrokeKind::Middle,
        );
    }
    resp.clicked()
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
    let (w, h) = (widths[0] + widths[1] + 6.0, 38.0);
    let r = Rect::from_min_size(right_center - vec2(w, h / 2.0), vec2(w, h));
    let left = Rect::from_min_size(r.min + vec2(3.0, 3.0), vec2(widths[0], h - 6.0));
    let right = Rect::from_min_size(left.right_top(), vec2(widths[1], h - 6.0));
    let p = ui.painter();
    p.rect_filled(r, CornerRadius::same(14), theme.raised);
    let t =
        ui.ctx()
            .animate_bool_with_time(Id::unique(("choice", title)), *on, theme.motion.toggle);
    let knob = Rect::from_min_max(left.min.lerp(right.min, t), left.max.lerp(right.max, t));
    p.rect_filled(knob, CornerRadius::same(11), theme.text);
    let mut changed = false;
    for (i, (cell, name)) in [left, right].into_iter().zip(options).enumerate() {
        let picked = *on == (i == 1);
        let resp = ui.interact(cell, Id::unique(("choice", title, i)), Sense::click());
        let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
        let spoken = name.to_owned();
        resp.widget_info(move || WidgetInfo::selected(Role::RadioButton, true, picked, &spoken));
        let near = if i == 1 { t } else { 1.0 - t };
        let idle = if resp.hovered() {
            theme.text
        } else {
            theme.muted
        };
        text(name)
            .size(14.0)
            .weight(500.0)
            .color(idle.lerp_to_gamma(theme.background, near))
            .at(p, cell.center(), Align2::CENTER_CENTER);
        // Клавиша Tab может увести за край прокрутки.
        if resp.gained_focus() && !ui.clip_rect().contains_rect(r) {
            ui.scroll_to_rect(r.expand(24.0), None);
        }
        focus(ui, &resp, 11);
        if resp.clicked() && !picked {
            *on = i == 1;
            changed = true;
        }
    }
    changed
}

pub fn pin_cells(p: &Painter, y: f32, digits: &str, active: bool) {
    let theme = Theme::current(p.ctx());
    let w = (FULL - 40.0) / 6.0;
    for i in 0..6 {
        let r = rect(X + i as f32 * (w + 8.0), y, w, 58.0);
        match digits.chars().nth(i) {
            Some(c) => {
                p.rect_filled(r, CornerRadius::same(18), theme.surface);
                text(&c.to_string()).size(24.0).weight(600.0).at(
                    p,
                    r.center(),
                    Align2::CENTER_CENTER,
                );
            }
            None => {
                let c = if active && i == digits.len() {
                    theme.text
                } else {
                    theme.raised
                };
                p.rect_stroke(
                    r,
                    CornerRadius::same(18),
                    Stroke::new(1.5, c),
                    StrokeKind::Inside,
                );
            }
        }
    }
}

pub struct Qr {
    link: String,
    cells: Vec<bool>,
    n: usize,
}

impl Qr {
    pub fn new(link: &str) -> Option<Self> {
        let q = qrcode::QrCode::with_error_correction_level(link, qrcode::EcLevel::L).ok()?;
        Some(Self {
            link: link.into(),
            n: q.width(),
            cells: q
                .into_colors()
                .iter()
                .map(|c| *c == qrcode::Color::Dark)
                .collect(),
        })
    }
    pub fn is_for(&self, link: &str) -> bool {
        self.link == link
    }
    /// Соседние модули сливаются, скруглены только свободные углы. Глазки скруглены
    /// ровно на модуль: при большем радиусе часть сканеров перестаёт находить код.
    pub fn paint(&self, p: &Painter, plate: Rect) {
        p.rect_filled(plate, CornerRadius::same(36), TEXT);
        let n = self.n as i32;
        let k = 312.0 / n as f32;
        let o = plate.center() - vec2(156.0, 156.0);
        let cell = |x: i32, y: i32, s: i32| {
            Rect::from_min_size(
                o + vec2(x as f32, y as f32) * k,
                vec2(s as f32, s as f32) * k,
            )
        };
        let r = |v: f32| CornerRadius::same((v * k).round() as u8);
        let dark = |x: i32, y: i32| {
            (0..n).contains(&x) && (0..n).contains(&y) && self.cells[(y * n + x) as usize]
        };
        for y in 0..n {
            for x in 0..n {
                let eye = (x < 7 && y < 7) || (x >= n - 7 && y < 7) || (x < 7 && y >= n - 7);
                if eye || !dark(x, y) {
                    continue;
                }
                let (up, down, left, right) = (
                    dark(x, y - 1),
                    dark(x, y + 1),
                    dark(x - 1, y),
                    dark(x + 1, y),
                );
                let c = |busy: bool| if busy { 0 } else { (0.4 * k).round() as u8 };
                p.rect_filled(
                    cell(x, y, 1),
                    CornerRadius {
                        nw: c(up || left),
                        ne: c(up || right),
                        sw: c(down || left),
                        se: c(down || right),
                    },
                    BG,
                );
            }
        }
        for (x, y) in [(0, 0), (n - 7, 0), (0, n - 7)] {
            p.rect_filled(cell(x, y, 7), r(1.0), BG);
            p.rect_filled(cell(x + 1, y + 1, 5), r(0.7), TEXT);
            p.rect_filled(cell(x + 2, y + 2, 3), r(0.6), BG);
        }
    }
}

/// Сколько плиток в стороне мозаики и просвет между ними.
const TILES: usize = 12;
const GAP: f32 = 2.0;

/// Порядок, в котором загораются плитки: сверху вниз, а край слегка рассыпан.
static ORDER: std::sync::LazyLock<Vec<(usize, usize)>> = std::sync::LazyLock::new(|| {
    let mut all: Vec<_> = (0..TILES * TILES).map(|i| (i / TILES, i % TILES)).collect();
    let height = |&(row, col): &(usize, usize)| {
        let noise = (((row * 73 + col * 151 + row * col * 37 + col * col * 29) * 2_654_435_761)
            >> 7)
            & 1023;
        row * 1000 + noise * 13 / 10
    };
    all.sort_by_key(height);
    all
});

/// Квадрат из плиток белеет сверху вниз. Там, где плитка легла на цифры, они темнеют.
pub fn progress(ui: &Ui, part: f32) {
    let theme = Theme::current(ui.ctx());
    let r = square();
    let p = ui.painter();
    let t = ui.ctx().animate_value_with_time(
        Id::unique("progress"),
        part.clamp(0.0, 1.0),
        theme.motion.progress,
    );
    let label = format!("{}%", (part * 100.0).floor() as u32);
    let digits = |p: &Painter, ink: Color32| {
        text(&label)
            .size(120.0)
            .weight(600.0)
            .color(ink)
            .at(p, r.center(), Align2::CENTER_CENTER)
    };
    // Края на целых точках, иначе просветы размываются.
    let edge = |i: usize| (i as f32 * (r.width() + GAP) / TILES as f32).round();
    let place = |(row, col): (usize, usize)| {
        let (first, last) = (0, TILES - 1);
        let mut round = CornerRadius::same(7);
        // Угловые плитки повторяют скругление всего квадрата.
        match (row, col) {
            (y, x) if y == first && x == first => round.nw = 28,
            (y, x) if y == first && x == last => round.ne = 28,
            (y, x) if y == last && x == first => round.sw = 28,
            (y, x) if y == last && x == last => round.se = 28,
            _ => {}
        }
        let end = vec2(edge(col + 1), edge(row + 1)) - vec2(GAP, GAP);
        (
            Rect::from_min_max(r.min + vec2(edge(col), edge(row)), r.min + end),
            round,
        )
    };
    for &tile in ORDER.iter() {
        let (cell, round) = place(tile);
        p.rect_filled(cell, round, theme.surface);
    }
    let ink = digits(p, theme.text);
    // Плитка вырастает из середины, поэтому между процентами тоже видно движение.
    const AT_ONCE: f32 = 3.0;
    let front = t * (ORDER.len() as f32 + AT_ONCE);
    for (n, &tile) in ORDER.iter().enumerate() {
        let grown = ((front - n as f32) / AT_ONCE).clamp(0.0, 1.0);
        if grown == 0.0 {
            break;
        }
        let (cell, round) = place(tile);
        let size = 0.3 + 0.7 * grown;
        let cell = Rect::from_center_size(cell.center(), cell.size() * size);
        p.rect_filled(cell, round * size, theme.text);
        // Вместе с просветом: так тёмные цифры остаются цельными.
        let cover = if grown == 1.0 {
            cell.expand(GAP / 2.0)
        } else {
            cell
        };
        if cover.intersects(ink) {
            digits(
                &p.with_clip_rect(cover.intersect(p.clip_rect())),
                theme.background,
            );
        }
    }
}

/// Ожидание: белый квадрат «дышит» радиусом скругления.
pub fn waiting(ui: &Ui, label: &str) {
    let theme = Theme::current(ui.ctx());
    let r = square();
    let p = ui.painter();
    p.rect_filled(r, CornerRadius::same(36), theme.surface);
    let t = (ui.input(|i| i.time) * theme.motion.pulse).sin() as f32 * 0.5 + 0.5;
    let c = r.center() - vec2(0.0, 28.0);
    let side = 84.0 + 20.0 * t;
    p.rect_filled(
        Rect::from_center_size(c, vec2(side, side)),
        CornerRadius::same((22.0 + 20.0 * (1.0 - t)) as u8),
        theme.text,
    );
    text(label).size(22.0).weight(600.0).width(340.0).at(
        p,
        c + vec2(0.0, 94.0),
        Align2::CENTER_CENTER,
    );
    if theme.motion.pulse != 0.0 {
        ui.ctx()
            .request_repaint_after(std::time::Duration::from_millis(16));
    }
}

pub fn done(ui: &Ui, label: &str) {
    let theme = Theme::current(ui.ctx());
    let r = square();
    let p = ui.painter();
    p.rect_filled(r, CornerRadius::same(36), theme.text);
    icon(
        p,
        Icon::Check,
        r.center() - vec2(0.0, 26.0),
        112.0,
        theme.background,
    );
    text(label)
        .size(22.0)
        .weight(600.0)
        .color(theme.background)
        .at(p, r.center() + vec2(0.0, 68.0), Align2::CENTER_CENTER);
}

pub fn failed(ui: &Ui, title: &str, message: &str) {
    let theme = Theme::current(ui.ctx());
    let r = square();
    let p = ui.painter();
    p.rect_filled(r, CornerRadius::same(36), theme.surface);
    text(title).size(28.0).weight(600.0).at(
        p,
        r.left_bottom() + vec2(28.0, -150.0),
        Align2::LEFT_BOTTOM,
    );
    text(message).color(theme.error).width(336.0).rows(5).at(
        p,
        r.left_bottom() + vec2(28.0, -138.0),
        Align2::LEFT_TOP,
    );
}

/// Значок приложения без внешних файлов.
pub fn app_icon(size: u32) -> egui::IconData {
    let k = size as f32 / 22.0;
    let cover = |x: f32, y: f32, cx: f32, cy: f32, half: f32, rad: f32| {
        let dx = ((x - cx).abs() - half + rad).max(0.0);
        let dy = ((y - cy).abs() - half + rad).max(0.0);
        (0.5 - ((dx * dx + dy * dy).sqrt() - rad) * k).clamp(0.0, 1.0)
    };
    let mut rgba = Vec::new();
    for y in 0..size {
        for x in 0..size {
            let (u, v) = ((x as f32 + 0.5) / k, (y as f32 + 0.5) / k);
            let a = cover(u, v, 11.0, 11.0, 11.0, 7.0);
            let d = cover(u, v, 14.0, 8.0, 3.0, 2.0);
            let g = (244.0 + (10.0 - 244.0) * d) as u8;
            rgba.extend([g, g, g, (a * 255.0) as u8]);
        }
    }
    egui::IconData {
        rgba,
        width: size,
        height: size,
    }
}

#[cfg(doctest)]
#[doc = include_str!("../GUIDE.md")]
struct Guide;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn icon_and_layout() {
        let icon = app_icon(64);
        assert_eq!(icon.rgba.len(), 64 * 64 * 4);
        assert_eq!(square().width(), W - 2.0 * X);
        assert!(Qr::new("https://example.org").is_some());
    }
}
