use crate::{Effects, FULL, Icon, Theme, Tokens, X, controls::reading, icon, rect, square, text};
use egui::{
    Align2, CornerRadius, Painter, Rect, Role, Sense, Stroke, StrokeKind, Ui, WidgetInfo, vec2,
};
pub fn pin_cells(p: &Painter, y: f32, digits: &str, active: bool) {
    PinStyle::default().paint(p, rect(X, y, FULL, 58.0), digits, active)
}

/// Display only. The caller owns validation, input and secret storage.
#[derive(Clone, Copy, Debug)]
pub struct PinStyle {
    pub count: usize,
    pub gap: f32,
    pub radius: u8,
    pub size: f32,
    pub mask: Option<char>,
}
impl Default for PinStyle {
    fn default() -> Self {
        Self {
            count: 6,
            gap: 8.0,
            radius: 18,
            size: 24.0,
            mask: None,
        }
    }
}
impl PinStyle {
    pub fn paint(self, p: &Painter, area: Rect, digits: &str, active: bool) {
        let tokens = Tokens::from_theme(&Theme::current(p.ctx()));
        self.paint_with(p, tokens, area, digits, active);
    }

    pub(crate) fn paint_with(self, p: &Painter, t: Tokens, area: Rect, digits: &str, active: bool) {
        if !area.is_positive() || self.count == 0 {
            return;
        }
        let count = self.count.min(64);
        let gap = self.gap.max(0.0).min(area.width() / (2 * count) as f32);
        let w = (area.width() - (count - 1) as f32 * gap) / count as f32;
        let mut chars = digits.chars();
        let mut next = active;
        for i in 0..count {
            let r = rect(
                area.left() + i as f32 * (w + gap),
                area.top(),
                w,
                area.height(),
            );
            if let Some(ch) = chars.next() {
                p.rect_filled(r, self.radius, t.surface);
                text(&self.mask.unwrap_or(ch).to_string())
                    .size(self.size.min(w).min(r.height() * 0.7))
                    .weight(600.0)
                    .color(t.ink)
                    .width(w)
                    .at(p, r.center(), Align2::CENTER_CENTER);
            } else {
                p.rect_stroke(
                    r,
                    self.radius,
                    Stroke::new(1.5, if next { t.ink } else { t.border }),
                    StrokeKind::Inside,
                );
                next = false;
            }
        }
    }
}

/// Экраны передачи не имеют ключа, поэтому узел для диктора отличает их место.
fn announce(ui: &Ui, area: Rect, words: &str) {
    let id = ui.make_persistent_id(("transfer", area.min.x.to_bits(), area.min.y.to_bits()));
    ui.interact(area, id, Sense::hover())
        .widget_info(|| WidgetInfo::labeled(Role::Status, ui.is_enabled(), words));
}

/// Сколько плиток в стороне мозаики и просвет между ними.
const TILES: usize = 12;
fn panel(area: Rect) -> (Rect, f32) {
    let side = area.width().min(area.height()).max(0.0);
    (
        Rect::from_center_size(area.center(), vec2(side, side)),
        side / FULL,
    )
}

/// Порядок, в котором загораются плитки: сверху вниз, а край слегка рассыпан.
static ORDER: std::sync::LazyLock<Vec<(usize, usize)>> = std::sync::LazyLock::new(|| {
    let mut all: Vec<_> = (0..TILES * TILES).map(|i| (i / TILES, i % TILES)).collect();
    let height = |&(row, col): &(usize, usize)| {
        let noise = (((row * 73 + col * 151 + row * col * 37 + col * col * 29)
            .wrapping_mul(2_654_435_761))
            >> 7)
            & 1023;
        row * 1000 + noise * 13 / 10
    };
    all.sort_by_key(height);
    all
});

/// Квадрат из плиток белеет сверху вниз. Там, где плитка легла на цифры, они темнеют.
pub fn progress(ui: &Ui, part: f32) {
    progress_in(ui, "progress", square(), part)
}

/// An independent transfer mosaic, centered in the available rectangle.
pub fn progress_in(ui: &Ui, key: impl std::hash::Hash + std::fmt::Debug, area: Rect, part: f32) {
    let (r, k) = panel(area);
    if k <= 0.0 || !ui.is_rect_visible(r) {
        return;
    }
    let theme = Theme::current(ui.ctx());
    let p = ui.painter();
    let gap = 2.0 * k;
    let part = crate::fraction(part);
    let id = ui.make_persistent_id(("progress", key));
    let motion = theme.motion.progress;
    let t = Effects::current(ui.ctx())
        .progress
        .value(ui.ctx(), id, part, motion);
    let label = format!("{}%", (part * 100.0).floor() as u32);
    ui.interact(r, id, Sense::hover())
        .widget_info(|| WidgetInfo {
            // The same rounding as on the screen: 99.6% is not finished yet.
            label: Some(label.clone()),
            ..reading(ui, Role::ProgressIndicator, part)
        });
    let (digits, _) = text(&label)
        .size(120.0 * k)
        .width(r.width())
        .weight(600.0)
        .layout(p, Align2::CENTER_CENTER, Default::default());
    let ink = Rect::from_center_size(r.center(), digits.size());
    let origin = ink.center_top();
    // Края на целых точках, иначе просветы размываются.
    let edge = |i: usize| (i as f32 * (FULL + 2.0) / TILES as f32).round() * k;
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
        let end = vec2(edge(col + 1), edge(row + 1)) - vec2(gap, gap);
        (
            Rect::from_min_max(r.min + vec2(edge(col), edge(row)), r.min + end),
            round * k,
        )
    };
    for &tile in ORDER.iter() {
        let (cell, round) = place(tile);
        p.rect_filled(cell, round, theme.surface);
    }
    p.galley(origin, digits.clone(), theme.text);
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
            cell.expand(gap / 2.0)
        } else {
            cell
        };
        if cover.intersects(ink) {
            p.with_clip_rect(cover.intersect(p.clip_rect()))
                .galley_with_override_text_color(origin, digits.clone(), theme.background);
        }
    }
}

/// Ожидание: белый квадрат «дышит» радиусом скругления.
pub fn waiting(ui: &Ui, label: &str) {
    waiting_in(ui, square(), label)
}

pub fn waiting_in(ui: &Ui, area: Rect, label: &str) {
    let (r, k) = panel(area);
    if k <= 0.0 || !ui.is_rect_visible(r) {
        return;
    }
    announce(ui, r, label);
    let theme = Theme::current(ui.ctx());
    let p = ui.painter();
    p.rect_filled(r, CornerRadius::same(36) * k, theme.surface);
    let depth = crate::fraction(Effects::current(ui.ctx()).pulse_depth);
    let animate = theme.motion.pulse.is_finite() && theme.motion.pulse != 0.0 && depth > 0.0;
    let t = if animate {
        (ui.input(|i| i.time) * theme.motion.pulse).sin() as f32 * 0.5 * depth + 0.5
    } else {
        0.5
    };
    let c = r.center() - vec2(0.0, 28.0) * k;
    let side = (84.0 + 20.0 * t) * k;
    p.rect_filled(
        Rect::from_center_size(c, vec2(side, side)),
        CornerRadius::same((22.0 + 20.0 * (1.0 - t)) as u8) * k,
        theme.text,
    );
    text(label)
        .size(22.0 * k)
        .weight(600.0)
        .width(340.0 * k)
        .at(p, c + vec2(0.0, 94.0) * k, Align2::CENTER_CENTER);
    if animate {
        ui.ctx()
            .request_repaint_after(std::time::Duration::from_millis(16));
    }
}

pub fn done(ui: &Ui, label: &str) {
    done_in(ui, square(), label)
}

pub fn done_in(ui: &Ui, area: Rect, label: &str) {
    let (r, k) = panel(area);
    if k <= 0.0 || !ui.is_rect_visible(r) {
        return;
    }
    announce(ui, r, label);
    let theme = Theme::current(ui.ctx());
    let p = ui.painter();
    p.rect_filled(r, CornerRadius::same(36) * k, theme.text);
    icon(
        p,
        Icon::Check,
        r.center() - vec2(0.0, 26.0) * k,
        112.0 * k,
        theme.background,
    );
    text(label)
        .size(22.0 * k)
        .width(r.width())
        .weight(600.0)
        .color(theme.background)
        .at(p, r.center() + vec2(0.0, 68.0) * k, Align2::CENTER_CENTER);
}

pub fn failed(ui: &Ui, title: &str, message: &str) {
    failed_in(ui, square(), title, message)
}

pub fn failed_in(ui: &Ui, area: Rect, title: &str, message: &str) {
    let (r, k) = panel(area);
    if k <= 0.0 || !ui.is_rect_visible(r) {
        return;
    }
    announce(ui, r, &format!("{title} {message}"));
    let theme = Theme::current(ui.ctx());
    let p = ui.painter();
    p.rect_filled(r, CornerRadius::same(36) * k, theme.surface);
    text(title)
        .size(28.0 * k)
        .width(336.0 * k)
        .weight(600.0)
        .at(
            p,
            r.left_bottom() + vec2(28.0, -150.0) * k,
            Align2::LEFT_BOTTOM,
        );
    text(message)
        .size(15.0 * k)
        .color(theme.error)
        .width(336.0 * k)
        .rows(5)
        .at(
            p,
            r.left_bottom() + vec2(28.0, -138.0) * k,
            Align2::LEFT_TOP,
        );
}
