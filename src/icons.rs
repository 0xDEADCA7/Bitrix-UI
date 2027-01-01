use crate::{IconSet, Theme};
use egui::{Color32, CornerRadius, Painter, Pos2, Rect, Shape, Stroke, StrokeKind, vec2};
// ------------------------------------------------------------------- icons

// Both subset fonts use U+E000 + this fixed index. Append new variants only.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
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

/// Draws an icon on a 24×24 grid.
pub fn icon(p: &Painter, i: Icon, center: Pos2, size: f32, color: Color32) {
    icon_with(p, IconSet::current(p.ctx()), i, center, size, color);
}

/// Override the pack for a single glyph. Fall back to the vector path before fonts load.
pub fn icon_with(p: &Painter, set: IconSet, i: Icon, center: Pos2, size: f32, color: Color32) {
    if !size.is_finite() || size <= 0.0 {
        return;
    }
    if let Some(family) = set.family()
        && p.ctx().fonts(|fonts| fonts.families().contains(&family))
    {
        let glyph = char::from_u32(0xe000 + i as u32).unwrap();
        p.text(
            center,
            egui::Align2::CENTER_CENTER,
            glyph,
            egui::FontId::new(size, family),
            color,
        );
        return;
    }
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
        // Rounded ends, as in the mock-up.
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

// ---------------------------------------------------------------- elements
