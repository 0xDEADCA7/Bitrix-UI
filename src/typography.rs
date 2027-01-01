use crate::{FULL, Theme};
use egui::{
    Align2, Color32, FontFamily, FontId, Painter, Pos2, Rect, Vec2,
    epaint::text::{LayoutJob, TextFormat, TextWrapping, VariationCoords},
    pos2,
};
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
    /// The size this text takes once wrapped to `width` and `rows`. Nothing is drawn.
    pub fn measure(self, p: &Painter) -> Vec2 {
        let (galley, _) = self.layout(p, Align2::LEFT_TOP, TextLayout::default());
        galley.size()
    }

    pub fn at(self, p: &Painter, pos: Pos2, align: Align2) -> Rect {
        self.at_with(p, pos, align, TextLayout::default())
    }

    pub fn at_with(self, p: &Painter, pos: Pos2, align: Align2, layout: TextLayout) -> Rect {
        let (galley, color) = self.layout(p, align, layout);
        let r = align.anchor_size(pos, galley.size());
        // With row alignment, the galley is measured from the anchor point.
        p.galley(pos2(pos.x, r.top()), galley, color);
        r
    }

    pub(crate) fn layout(
        self,
        p: &Painter,
        align: Align2,
        layout: TextLayout,
    ) -> (std::sync::Arc<egui::Galley>, Color32) {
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
                extra_letter_spacing: layout.tracking.unwrap_or(self.size * tight),
                line_height: Some(
                    layout
                        .line_height
                        .unwrap_or_else(|| (self.size * 1.3).round())
                        .max(1.0),
                ),
                coords: VariationCoords::new([(b"wght", self.weight)]),
                ..Default::default()
            },
        );
        job.wrap = TextWrapping {
            max_width: self.width.max(0.0),
            max_rows: self.rows.max(1),
            break_anywhere: self.rows == 1,
            overflow_character: layout.overflow,
        };
        job.halign = align.x();
        (p.layout_job(job), color)
    }
}

/// Optional spacing in points. Set overflow to None to suppress the ellipsis.
#[derive(Clone, Copy, Debug)]
pub struct TextLayout {
    pub tracking: Option<f32>,
    pub line_height: Option<f32>,
    pub overflow: Option<char>,
}
impl Default for TextLayout {
    fn default() -> Self {
        Self {
            tracking: None,
            line_height: None,
            overflow: Some('…'),
        }
    }
}
