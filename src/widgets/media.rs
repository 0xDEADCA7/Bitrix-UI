use super::{
    Tokens, WidgetStyle, press, reserve,
    visual::{Skin, pointer, track},
};
use crate::{focus, text};
use egui::{
    Align2, Color32, ColorImage, Id, Image, Key, Modifiers, Rect, Response, Role, Sense, Stroke,
    StrokeKind, TextureHandle, TextureOptions, Ui, UiBuilder, Vec2, Widget, WidgetInfo,
    load::SizedTexture, pos2, vec2,
};
use std::{fmt::Debug, hash::Hash};

/// How much of a faded picture is left.
const FADED: f32 = 0.45;
const BADGE_HEIGHT: f32 = 22.0;
const BADGE_SIZE: f32 = 12.0;
const BADGE_PADDING: f32 = 8.0;
/// Lines of the title that stands in for a missing picture.
const TITLE_ROWS: usize = 3;

const BANNER_TITLE: f32 = 28.0;
/// From this width on a captioned banner has a larger title.
const WIDE_BANNER: f32 = 560.0;
const WIDE_BANNER_TITLE: f32 = 44.0;
const CAPTION_PADDING: f32 = 24.0;
const CAPTION_ROWS: usize = 2;
/// The largest logo: its width and its share of the banner height.
const LOGO_WIDTH: f32 = 320.0;
const LOGO_SHARE: f32 = 0.5;

fn is_drawable(texture: &SizedTexture) -> bool {
    texture.size.is_finite() && texture.size.min_elem() > 0.0
}

/// The part of a picture that fills the area without distortion.
fn crop(picture: Vec2, area: Vec2) -> Rect {
    let scale = (area.x / picture.x).max(area.y / picture.y);
    Rect::from_center_size(pos2(0.5, 0.5), area / (picture * scale))
}

/// A rounded picture. Until it arrives, its title is shown on a plain surface.
struct Picture<'a> {
    title: &'a str,
    texture: Option<SizedTexture>,
    title_size: f32,
    radius: u8,
    opacity: f32,
}

impl Picture<'_> {
    fn paint(self, ui: &Ui, s: Skin, id: Id, area: Rect) {
        let texture = self.texture.filter(is_drawable);
        let goal = if texture.is_some() { 1.0 } else { 0.0 };
        let shown = s.animate(ui, id.with("picture"), goal);
        if shown < 1.0 {
            let rest = 1.0 - shown;
            ui.painter()
                .rect_filled(area, self.radius, s.t.surface.gamma_multiply(rest));
            text(self.title)
                .size(self.title_size)
                .weight(s.m.weight)
                .color(s.t.muted.gamma_multiply(rest))
                .width((area.width() - 2.0 * s.t.gap).max(0.0))
                .rows(TITLE_ROWS)
                .at(ui.painter(), area.center(), Align2::CENTER_CENTER);
        }
        if let Some(texture) = texture {
            Image::new(texture)
                .uv(crop(texture.size, area.size()))
                .tint(Color32::WHITE.gamma_multiply(shown * self.opacity))
                .corner_radius(self.radius)
                .paint_at(ui, area);
        }
    }
}

/// A catalog cover. A click opens the record, a [`Menu`](crate::Menu) can be attached to it.
#[must_use]
pub struct Poster<'a> {
    key: Id,
    title: &'a str,
    picture: Option<SizedTexture>,
    badge: &'a str,
    part: Option<f32>,
    faded: bool,
    style: WidgetStyle,
}
impl<'a> Poster<'a> {
    /// Pass `None` while the picture is loading or when there is none.
    pub fn new(key: impl Hash + Debug, title: &'a str, picture: Option<SizedTexture>) -> Self {
        Self {
            key: Id::unique(key),
            title,
            picture,
            badge: "",
            part: None,
            faded: false,
            style: WidgetStyle::default(),
        }
    }
    /// One or two words about the state of the record.
    pub fn badge(mut self, words: &'a str) -> Self {
        self.badge = words;
        self
    }
    /// Share of a running task, drawn along the lower edge.
    pub fn part(mut self, part: Option<f32>) -> Self {
        self.part = part.map(crate::fraction);
        self
    }
    /// Dim a record that is not ready to use.
    pub fn faded(mut self, faded: bool) -> Self {
        self.faded = faded;
        self
    }
    pub fn style(mut self, style: WidgetStyle) -> Self {
        self.style = style;
        self
    }
}
impl Widget for Poster<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let s = self.style.resolve(ui);
        let width = s.width.unwrap_or(f32::INFINITY).min(ui.available_width());
        let height = s.height.unwrap_or(width / s.m.poster_ratio);
        let area = reserve(ui, Some(width), height);
        let response = press(ui, ui.make_persistent_id(("poster", self.key)), area, true);
        response.widget_info(|| {
            let words = [self.title, self.badge].join(" ");
            WidgetInfo::labeled(Role::Button, ui.is_enabled(), words.trim_end())
        });
        if !ui.is_rect_visible(area) {
            return response;
        }
        let picture = Picture {
            title: self.title,
            texture: self.picture,
            title_size: s.t.font_size,
            radius: s.m.poster_radius,
            opacity: if self.faded { FADED } else { 1.0 },
        };
        picture.paint(ui, s, response.id, area);
        let light = Color32::WHITE.gamma_multiply(s.feedback(ui, &response));
        ui.painter().rect_filled(area, s.m.poster_radius, light);

        let mut inner = area.shrink(s.t.gap);
        if let Some(part) = self.part.filter(|_| inner.is_positive()) {
            let line = inner.with_min_y(inner.bottom() - s.m.track);
            track(ui, line, 1.0, s.m.track, s.t.border);
            let part = s.animate(ui, response.id.with("part"), part);
            track(ui, line, part, s.m.track, s.t.accent);
            inner.max.y = line.top() - s.t.gap;
        }
        if !self.badge.is_empty() && inner.is_positive() {
            badge(ui, s.t, inner, self.badge);
        }
        focus(ui, &response, s.m.poster_radius);
        response
    }
}

/// A caption in the lower left corner, readable on any picture.
fn badge(ui: &Ui, t: Tokens, area: Rect, words: &str) {
    let (galley, _) = text(words)
        .size(BADGE_SIZE)
        .weight(500.0)
        .color(t.ink)
        .width((area.width() - 2.0 * BADGE_PADDING).max(0.0))
        .layout(ui.painter(), Align2::LEFT_CENTER, Default::default());
    let size = vec2(galley.size().x + 2.0 * BADGE_PADDING, BADGE_HEIGHT);
    let plate = Align2::LEFT_BOTTOM.anchor_size(area.left_bottom(), size);
    ui.painter()
        .rect_filled(plate, (BADGE_HEIGHT / 2.0) as u8, t.background);
    let corner = plate.center() - galley.size() / 2.0;
    ui.painter().galley(corner, galley, t.ink);
}

/// A wide picture at the top of a record. Display only.
#[must_use]
pub struct Banner<'a> {
    key: Id,
    title: &'a str,
    picture: Option<SizedTexture>,
    caption: Option<&'a str>,
    logo: Option<SizedTexture>,
    style: WidgetStyle,
}
impl<'a> Banner<'a> {
    pub fn new(key: impl Hash + Debug, title: &'a str, picture: Option<SizedTexture>) -> Self {
        Self {
            key: Id::unique(key),
            title,
            picture,
            caption: None,
            logo: None,
            style: WidgetStyle::default(),
        }
    }
    /// Write the title and a short note over the darkened lower part of the picture.
    pub fn caption(mut self, note: &'a str) -> Self {
        self.caption = Some(note);
        self
    }
    /// A transparent picture of the name. It replaces the written title of the caption.
    pub fn logo(mut self, logo: Option<SizedTexture>) -> Self {
        self.logo = logo.filter(is_drawable);
        self
    }
    pub fn style(mut self, style: WidgetStyle) -> Self {
        self.style = style;
        self
    }

    /// The name in the lower left corner and the note under it.
    fn write(&self, ui: &Ui, t: Tokens, area: Rect, note: &str) {
        let inner = area.shrink(CAPTION_PADDING);
        if !inner.is_positive() {
            return;
        }
        let mut corner = inner.left_bottom();
        if !note.is_empty() {
            let note = text(note).size(14.0).color(t.muted).width(inner.width());
            corner.y = note.at(ui.painter(), corner, Align2::LEFT_BOTTOM).top() - t.gap;
        }
        if let Some(logo) = self.logo {
            let room = vec2(
                LOGO_WIDTH.min(inner.width()),
                (corner.y - inner.top()).min(area.height() * LOGO_SHARE),
            );
            let scale = (room / logo.size).min_elem();
            let place = Align2::LEFT_BOTTOM.anchor_size(corner, logo.size * scale);
            if place.is_positive() {
                Image::new(logo).paint_at(ui, place);
            }
            return;
        }
        let size = if area.width() < WIDE_BANNER {
            BANNER_TITLE
        } else {
            WIDE_BANNER_TITLE
        };
        let title = text(self.title).size(size).weight(600.0).color(t.ink);
        let title = title.width(inner.width()).rows(CAPTION_ROWS);
        title.at(ui.painter(), corner, Align2::LEFT_BOTTOM);
    }
}

/// Covers the lower part of a picture with the background color, stronger towards the edge.
/// The gradient is a texture, because only a textured rectangle can have rounded corners.
fn shade(ui: &Ui, area: Rect, radius: u8, color: Color32) {
    const STEPS: usize = 64;
    /// The part of the picture that stays clear.
    const CLEAR: f32 = 0.35;
    const STRONGEST: f32 = 0.9;
    let id = Id::unique("bitrix-banner-shade");
    let known = ui.data(|data| data.get_temp::<TextureHandle>(id));
    let texture = known.unwrap_or_else(|| {
        let step = |row: usize| {
            let part = (row as f32 / (STEPS - 1) as f32 - CLEAR) / (1.0 - CLEAR);
            Color32::WHITE.gamma_multiply(part.max(0.0) * STRONGEST)
        };
        let image = ColorImage::new([1, STEPS], (0..STEPS).map(step).collect());
        let texture = ui
            .ctx()
            .load_texture("banner-shade", image, TextureOptions::LINEAR);
        ui.data_mut(|data| data.insert_temp(id, texture.clone()));
        texture
    });
    Image::new(SizedTexture::from_handle(&texture))
        .tint(color)
        .corner_radius(radius)
        .paint_at(ui, area);
}
impl Widget for Banner<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let s = self.style.resolve(ui);
        let area = s.area(ui, s.m.banner);
        let id = ui.make_persistent_id(("banner", self.key));
        let response = ui.interact(area, id, Sense::hover());
        response.widget_info(|| WidgetInfo::labeled(Role::Image, ui.is_enabled(), self.title));
        if ui.is_rect_visible(area) {
            let picture = Picture {
                title: if self.caption.is_some() {
                    ""
                } else {
                    self.title
                },
                texture: self.picture,
                title_size: BANNER_TITLE,
                radius: s.m.banner_radius,
                opacity: 1.0,
            };
            picture.paint(ui, s, id, area);
            if let Some(note) = self.caption {
                shade(ui, area, s.m.banner_radius, s.t.background);
                self.write(ui, s.t, area, note);
            }
        }
        response
    }
}

/// A row of wide thumbnails that chooses what the big picture above it shows. A long row slides
/// to keep the chosen one in the middle.
#[must_use]
pub struct Filmstrip<'a> {
    key: Id,
    pictures: &'a [Option<SizedTexture>],
    selected: &'a mut usize,
    label: &'a str,
    style: WidgetStyle,
}
impl<'a> Filmstrip<'a> {
    /// Pass `None` in place of a picture that is still loading.
    pub fn new(
        key: impl Hash + Debug,
        pictures: &'a [Option<SizedTexture>],
        selected: &'a mut usize,
    ) -> Self {
        Self {
            key: Id::unique(key),
            pictures,
            selected,
            label: "",
            style: WidgetStyle::default(),
        }
    }
    /// What the pictures are, for a screen reader.
    pub fn label(mut self, words: &'a str) -> Self {
        self.label = words;
        self
    }
    pub fn style(mut self, style: WidgetStyle) -> Self {
        self.style = style;
        self
    }
}
impl Widget for Filmstrip<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        const RATIO: f32 = 16.0 / 9.0;
        let s = self.style.resolve(ui);
        let area = s.area(ui, s.m.frame);
        let id = ui.make_persistent_id(("filmstrip", self.key));
        let mut response = press(ui, id, area, !self.pictures.is_empty());
        let Some(last) = self.pictures.len().checked_sub(1) else {
            return response;
        };
        let before = (*self.selected).min(last);
        let size = vec2(area.height() * RATIO, area.height());
        let step = size.x + s.t.gap;
        let hidden = (step * last as f32 + size.x - area.width()).max(0.0);
        let shift = |index: usize| {
            let middle = step * index as f32 + size.x / 2.0 - area.width() / 2.0;
            middle.clamp(0.0, hidden)
        };
        let shown = s.animate(ui, id.with("shift"), shift(before)).min(hidden);
        let frame = |index: usize| {
            let corner = area.min + vec2(step * index as f32 - shown, 0.0);
            Rect::from_min_size(corner, size)
        };

        let mut chosen = before;
        if let Some(place) = pointer(ui, &response).filter(|_| response.clicked()) {
            let under = (0..=last).find(|index| frame(*index).contains(place));
            chosen = under.unwrap_or(before);
            response.request_focus();
        }
        if response.has_focus() {
            crate::input::capture_arrows(ui, id);
            chosen = ui.input_mut(|input| {
                let mut key = |key| input.consume_key(Modifiers::NONE, key);
                if key(Key::ArrowLeft) {
                    chosen.saturating_sub(1)
                } else if key(Key::ArrowRight) {
                    (chosen + 1).min(last)
                } else {
                    chosen
                }
            });
        }
        if ui.is_enabled() && chosen != *self.selected {
            *self.selected = chosen;
            response.mark_changed();
            ui.ctx().request_repaint();
        }
        response.widget_info(|| {
            let number = (chosen + 1) as f64;
            WidgetInfo::slider(ui.is_enabled(), number, self.label)
        });
        if !ui.is_rect_visible(area) {
            return response;
        }

        let mut strip = ui.new_child(UiBuilder::new().max_rect(area));
        strip.shrink_clip_rect(area);
        for (index, texture) in self.pictures.iter().enumerate() {
            let place = frame(index);
            if !strip.is_rect_visible(place) {
                continue;
            }
            let is_chosen = index == chosen;
            let is_under = response.hover_pos().is_some_and(|pos| place.contains(pos));
            let picture = Picture {
                title: "",
                texture: *texture,
                title_size: s.t.font_size,
                radius: s.t.radius,
                opacity: if is_chosen || is_under { 1.0 } else { FADED },
            };
            picture.paint(&strip, s, id.with(index), place);
            if is_chosen {
                let line = Stroke::new(s.m.stroke, s.t.accent);
                let painter = strip.painter();
                painter.rect_stroke(place, s.t.radius, line, StrokeKind::Inside);
            }
        }
        focus(ui, &response, s.t.radius);
        response
    }
}

/// One record of a side list: picture, title and a short note at the right edge.
#[must_use]
pub struct ListItem<'a> {
    key: Id,
    title: &'a str,
    picture: Option<Option<SizedTexture>>,
    note: &'a str,
    selected: bool,
    faded: bool,
    style: WidgetStyle,
}
impl<'a> ListItem<'a> {
    pub fn new(key: impl Hash + Debug, title: &'a str) -> Self {
        Self {
            key: Id::unique(key),
            title,
            picture: None,
            note: "",
            selected: false,
            faded: false,
            style: WidgetStyle::default(),
        }
    }
    /// Reserve a place for the picture. `None` leaves it empty until the picture arrives.
    pub fn picture(mut self, picture: Option<SizedTexture>) -> Self {
        self.picture = Some(picture);
        self
    }
    pub fn note(mut self, words: &'a str) -> Self {
        self.note = words;
        self
    }
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }
    /// Mute the title of a record that is not ready to use.
    pub fn faded(mut self, faded: bool) -> Self {
        self.faded = faded;
        self
    }
    pub fn style(mut self, style: WidgetStyle) -> Self {
        self.style = style;
        self
    }
}
impl Widget for ListItem<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        const PICTURE: f32 = 26.0;
        const PICTURE_RADIUS: u8 = 8;
        let s = self.style.resolve(ui);
        let area = s.area(ui, s.t.height);
        let response = press(ui, ui.make_persistent_id(("item", self.key)), area, true);
        response.widget_info(|| {
            let words = [self.title, self.note].join(" ");
            let on = ui.is_enabled();
            WidgetInfo::selected(Role::Button, on, self.selected, words.trim_end())
        });
        if !ui.is_rect_visible(area) {
            return response;
        }
        let fill = if self.selected {
            s.t.border
        } else {
            s.t.background
        };
        crate::plate(ui, &response, s.t.radius, fill);

        let mut inner = area.shrink2(vec2(s.t.gap, 0.0));
        if let Some(texture) = self.picture {
            let side = PICTURE.min(area.height()).min(inner.width().max(0.0));
            let place = Align2::LEFT_CENTER.anchor_size(inner.left_center(), vec2(side, side));
            let picture = Picture {
                title: "",
                texture,
                title_size: s.t.font_size,
                radius: PICTURE_RADIUS,
                opacity: if self.faded { FADED } else { 1.0 },
            };
            picture.paint(ui, s, response.id, place);
            inner.min.x = place.right() + s.t.gap;
        }
        if !self.note.is_empty() && inner.is_positive() {
            let place = text(self.note)
                .size(s.t.font_size)
                .color(s.t.muted)
                .width(inner.width())
                .at(ui.painter(), inner.right_center(), Align2::RIGHT_CENTER);
            inner.max.x = place.left() - s.t.gap;
        }
        text(self.title)
            .size(s.t.font_size)
            .weight(500.0)
            .color(if self.faded { s.t.muted } else { s.t.ink })
            .width(inner.width().max(0.0))
            .at(ui.painter(), inner.left_center(), Align2::LEFT_CENTER);
        response
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crop_fills_the_area_from_the_center() {
        let wide = crop(vec2(200.0, 100.0), vec2(50.0, 50.0));
        assert_eq!(wide, Rect::from_min_max(pos2(0.25, 0.0), pos2(0.75, 1.0)));
        let same = crop(vec2(30.0, 40.0), vec2(300.0, 400.0));
        assert_eq!(same, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)));
    }
}
