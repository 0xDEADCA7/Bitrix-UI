use super::Tokens;
use crate::text;
use egui::{
    Align2, Color32, Rect, Response, Role, Sense, Stroke, Ui, Widget, WidgetInfo,
    load::SizedTexture, pos2, vec2,
};
use unicode_segmentation::UnicodeSegmentation;

/// First graphemes of the first and last words. Combining accents and emoji stay intact.
pub fn initials(name: &str) -> String {
    let mut parts = name.split_whitespace();
    let Some(first) = parts.next() else {
        return "?".into();
    };
    [Some(first), parts.next_back()]
        .into_iter()
        .flatten()
        .filter_map(|s| s.graphemes(true).next())
        .collect::<String>()
        .to_uppercase()
}

/// Optional extra colors for portraits, presence and favorites. Independent of the main accent.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DetailPalette {
    #[default]
    Bitrix,
    Colorful,
}

impl DetailPalette {
    pub fn install(self, ctx: &egui::Context) {
        ctx.data_mut(|d| d.insert_temp(egui::Id::unique("bitrix.details"), self));
        ctx.request_repaint();
    }

    pub fn current(ctx: &egui::Context) -> Self {
        ctx.data(|d| d.get_temp(egui::Id::unique("bitrix.details")))
            .unwrap_or_default()
    }

    pub fn presence(self, state: Presence, tokens: Tokens) -> Color32 {
        if self == Self::Colorful {
            return state.color();
        }
        match state {
            Presence::Online => tokens.accent,
            Presence::Away => tokens.muted,
            Presence::Busy => tokens.accent.lerp_to_gamma(tokens.muted, 0.5),
            Presence::Offline => tokens.muted.lerp_to_gamma(tokens.background, 0.5),
        }
    }

    pub(super) fn favorite(self, tokens: Tokens) -> Color32 {
        match self {
            Self::Bitrix => tokens.accent,
            Self::Colorful => Color32::from_rgb(255, 201, 97),
        }
    }
}

#[derive(Clone, Copy)]
enum Indicator {
    Status(Presence),
    Custom(Color32),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Presence {
    Online,
    Away,
    Busy,
    Offline,
}
impl Presence {
    /// Explicit multicolor swatch. Use Avatar::presence to follow the current palette.
    pub fn color(self) -> Color32 {
        match self {
            Self::Online => Color32::from_rgb(83, 211, 149),
            Self::Away => Color32::from_rgb(250, 186, 86),
            Self::Busy => Color32::from_rgb(251, 114, 120),
            Self::Offline => Color32::from_rgb(137, 144, 157),
        }
    }
}

/// Pass a ready texture from the host, or leave it unset while loading.
#[derive(Clone, Copy)]
#[must_use]
pub struct Avatar<'a> {
    name: &'a str,
    image: Option<SizedTexture>,
    fallback: Option<&'a str>,
    colors: Option<(Color32, Color32)>,
    presence: Option<Indicator>,
    size: f32,
    radius: Option<u8>,
    face: Option<u64>,
}

impl<'a> Avatar<'a> {
    pub fn new(name: &'a str) -> Self {
        Self {
            name,
            image: None,
            fallback: None,
            colors: None,
            presence: None,
            size: 40.0,
            radius: None,
            face: None,
        }
    }
    pub fn size(mut self, points: f32) -> Self {
        self.size = points.clamp(1.0, 510.0);
        self
    }
    pub fn radius(mut self, radius: u8) -> Self {
        self.radius = Some(radius);
        self
    }
    pub fn colors(mut self, fill: Color32, ink: Color32) -> Self {
        self.colors = Some((fill, ink));
        self
    }
    pub fn fallback(mut self, s: &'a str) -> Self {
        self.fallback = Some(s);
        self
    }
    pub fn image(mut self, source: impl Into<SizedTexture>) -> Self {
        self.image = Some(source.into());
        self
    }
    pub fn presence(mut self, state: Presence) -> Self {
        self.presence = Some(Indicator::Status(state));
        self
    }
    pub fn indicator(mut self, color: Color32) -> Self {
        self.presence = Some(Indicator::Custom(color));
        self
    }
    /// Deterministic, painted locally and independent of the display name.
    pub fn illustration(mut self, seed: u64) -> Self {
        self.face = Some(seed);
        self
    }
    pub fn name(&self) -> &str {
        self.name
    }

    fn corner(self, d: f32, t: Tokens) -> u8 {
        self.radius
            .unwrap_or_else(|| (d * t.radius as f32 / t.height.max(1.0)).round() as u8)
            .min((d / 2.0).ceil() as u8)
    }

    fn fallback_colors(self, palette: DetailPalette, t: Tokens) -> (Color32, Color32) {
        if let Some(colors) = self.colors {
            return colors;
        }
        if palette == DetailPalette::Bitrix {
            return (t.border, t.ink);
        }
        let seed = self.face.unwrap_or_else(|| {
            self.name
                .bytes()
                .fold(0u64, |h, x| h.wrapping_mul(31).wrapping_add(x as u64))
        });
        let colors = [
            (178, 162, 255),
            (255, 180, 132),
            (130, 221, 203),
            (255, 163, 193),
            (144, 198, 255),
            (247, 212, 117),
            (186, 224, 142),
        ];
        let (red, green, blue) = colors[(seed % colors.len() as u64) as usize];
        (
            Color32::from_rgb(red, green, blue),
            Color32::from_rgb(27, 24, 39),
        )
    }

    /// Paint inside a row without adding a second interaction target.
    pub fn paint(self, ui: &Ui, area: Rect) {
        let d = area.width().min(area.height()).max(0.0);
        if d <= 0.0 || !ui.is_rect_visible(area) {
            return;
        }
        let r = Rect::from_center_size(area.center(), vec2(d, d));
        let p = ui.painter().with_clip_rect(r.intersect(ui.clip_rect()));
        let t = Tokens::current(ui);
        let radius = self.corner(d, t);
        let palette = DetailPalette::current(ui.ctx());
        if let Some(texture) = self
            .image
            .filter(|s| s.size.is_finite() && s.size.x > 0.0 && s.size.y > 0.0)
        {
            let span = texture.size.min_elem();
            let uv = Rect::from_center_size(
                pos2(0.5, 0.5),
                vec2(span / texture.size.x, span / texture.size.y),
            );
            egui::Image::new(texture)
                .uv(uv)
                .corner_radius(radius)
                .paint_at(ui, r);
        } else {
            let (fill, ink) = self.fallback_colors(palette, t);
            p.rect_filled(r, radius, fill);
            if let Some(seed) = self.face {
                let v = |x: f32, y: f32| r.center() + vec2(x * d, y * d);
                let dx = if seed % 2 == 0 { -0.045 } else { 0.045 };
                let mask = fill.lerp_to_gamma(ink, 0.82);
                let head = Rect::from_center_size(v(dx, 0.02), vec2(d * 0.68, d * 0.57));
                p.rect_filled(
                    head,
                    ((0.16 + 0.05 * (seed % 4) as f32) * d).round() as u8,
                    mask,
                );
                for x in [-0.125, 0.125] {
                    let center = v(dx * 1.8 + x, -0.035);
                    if seed % 3 == 1 {
                        p.circle_stroke(center, d * 0.089, Stroke::new(d * 0.023, fill));
                        p.line_segment(
                            [v(dx * 1.8 - 0.037, -0.035), v(dx * 1.8 + 0.037, -0.035)],
                            Stroke::new(d * 0.02, fill),
                        );
                    }
                    if x > 0.0 && seed % 4 == 2 {
                        p.line_segment(
                            [center - vec2(d * 0.044, 0.0), center + vec2(d * 0.044, 0.0)],
                            Stroke::new(d * 0.035, fill),
                        );
                    } else {
                        p.circle_filled(center, d * 0.036, fill);
                    }
                }
                let smile = (0..=10)
                    .map(|i| {
                        let x = i as f32 / 5.0 - 1.0;
                        v(
                            dx * 1.8 + x * 0.087,
                            0.116
                                + if seed % 5 == 3 {
                                    0.0
                                } else {
                                    0.04 * (1.0 - x * x)
                                },
                        )
                    })
                    .collect();
                p.line(smile, Stroke::new(0.032 * d, fill));
            } else {
                let generated;
                let label = if let Some(s) = self.fallback {
                    s
                } else {
                    generated = initials(self.name);
                    &generated
                };
                text(label)
                    .size((d * 0.38).max(1.0))
                    .weight(650.0)
                    .width(d * 0.94)
                    .color(ink)
                    .at(&p, r.center(), Align2::CENTER_CENTER);
            }
        }
        if let Some(indicator) = self.presence {
            let c = match indicator {
                Indicator::Custom(color) => color,
                Indicator::Status(state) => palette.presence(state, t),
            };
            let at = r.center() + vec2(d * 0.337, d * 0.337);
            p.circle_filled(at, d * 0.151, t.background);
            p.circle_filled(at, d * 0.105, c);
        }
    }
}
impl Widget for Avatar<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let d = self.size.min(ui.available_width().max(0.0));
        let (area, response) = ui.allocate_exact_size(vec2(d, d), Sense::hover());
        self.paint(ui, area);
        response.widget_info(|| WidgetInfo::labeled(Role::Image, ui.is_enabled(), self.name));
        response.on_hover_text(self.name)
    }
}

/// Overlapping portraits and a final overflow count. The limit includes the count.
#[must_use]
pub struct AvatarGroup<'a> {
    items: &'a [Avatar<'a>],
    size: f32,
    overlap: f32,
    limit: usize,
}
impl<'a> AvatarGroup<'a> {
    pub fn new(items: &'a [Avatar<'a>]) -> Self {
        Self {
            items,
            size: 34.0,
            overlap: 0.12,
            limit: 5,
        }
    }
    pub fn size(mut self, points: f32) -> Self {
        self.size = points.clamp(1.0, 510.0);
        self
    }
    pub fn overlap(mut self, fraction: f32) -> Self {
        self.overlap = fraction.clamp(0.0, 0.75);
        self
    }
    pub fn limit(mut self, n: usize) -> Self {
        self.limit = n;
        self
    }
}
impl Widget for AvatarGroup<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let available = ui.available_width().max(0.0);
        let d = self.size.min(available);
        if d == 0.0 || self.items.is_empty() || self.limit == 0 {
            return ui.allocate_response(egui::Vec2::ZERO, Sense::hover());
        }
        let step = d * (1.0 - self.overlap);
        let count = self
            .items
            .len()
            .min(self.limit)
            .min(((available - d) / step).floor() as usize + 1);
        let width = d + step * (count - 1) as f32;
        let (r, response) = ui.allocate_exact_size(vec2(width, d), Sense::hover());
        let tokens = Tokens::current(ui);
        for i in 0..count {
            let center = r.left_center() + vec2(d * 0.5 + i as f32 * step, 0.0);
            let area = Rect::from_center_size(center, vec2(d, d));
            let label;
            let avatar = if i + 1 == count && count < self.items.len() {
                label = format!("+{}", self.items.len() - i);
                Avatar::new(&label)
                    .fallback(&label)
                    .colors(tokens.surface, tokens.ink)
            } else {
                self.items[i]
            };
            if i > 0 {
                ui.painter().rect_filled(
                    area.expand(1.6),
                    avatar.corner(d, tokens).saturating_add(2),
                    tokens.background,
                );
            }
            avatar.paint(ui, area);
        }
        let names = || {
            self.items
                .iter()
                .map(|a| a.name)
                .collect::<Vec<_>>()
                .join(", ")
        };
        response.widget_info(|| WidgetInfo::labeled(Role::Image, ui.is_enabled(), names()));
        response.on_hover_ui(|ui| {
            ui.label(names());
        })
    }
}
