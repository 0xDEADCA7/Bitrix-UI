use crate::{BG, TEXT};
use egui::{CornerRadius, Painter, Rect, vec2};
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
    /// Neighboring modules merge, only free corners are rounded. The finder patterns are rounded
    /// by exactly one module: with a larger radius some scanners no longer find the code.
    pub fn paint(&self, p: &Painter, plate: Rect) {
        if !plate.is_positive() {
            return;
        }
        let scale = plate.width().min(plate.height()) / crate::FULL;
        p.rect_filled(plate, CornerRadius::same(36) * scale, TEXT);
        let n = self.n as i32;
        let k = 312.0 * scale / n as f32;
        let o = plate.center() - vec2(156.0, 156.0) * scale;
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
