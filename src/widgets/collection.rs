use super::{Avatar, Tokens, press, reserve};
use crate::paint::{Pulse, SLOW_FRAME, chevron};
use crate::{Direction, Icon, Page, Sort, focus, icon, text};
use egui::{
    Align2, Id, Rect, Response, Role, Sense, Stroke, Ui, Widget, WidgetInfo,
    accesskit::SortDirection, vec2,
};
use std::{fmt::Debug, hash::Hash};

/// The height of a column header as a part of the token height.
const HEADER_HEIGHT: f32 = 0.8;
const HEADER_WEIGHT: f32 = 550.0;
const HEADER_RADIUS: u8 = 5;
/// The arrow of a column: half of its size, its line and the distance from the label.
const SORT_ARROW: [f32; 2] = [3.2, 1.6];
const SORT_STROKE: f32 = 1.45;
const SORT_GAP: f32 = 12.0;
/// Half of the distance between the two arrows of an unsorted column.
const SORT_SPREAD: f32 = 2.8;
/// Room of the arrow, and of the arrow with the priority of the column.
const SORT_ROOM: f32 = 21.0;
const PRIORITY_ROOM: f32 = 38.0;
const PRIORITY_SIZE: f32 = 11.0;
const PRIORITY_GAP: f32 = 8.0;
/// Captions in rows are a little smaller than the text of the tokens.
const SMALLER: f32 = 1.0;
const MIN_FONT: f32 = 10.0;

/// The side of a page button as a part of the token height and, at most, of the width.
const PAGE_BUTTON: f32 = 0.85;
const PAGE_BUTTON_SHARE: f32 = 0.32;
const PAGE_GAP_SHARE: f32 = 0.06;
const PAGE_ARROW: [f32; 2] = [2.0, 4.0];
const PAGE_STROKE: f32 = 1.7;
const DISABLED: f32 = 0.45;

const IDENTITY_HEIGHT: f32 = 56.0;
/// The side of the portrait as a part of the row, and its limit.
const PORTRAIT: f32 = 0.7;
const MAX_PORTRAIT: f32 = 50.0;
/// A row lower than this many text sizes has room for the name only.
const TWO_LINES: f32 = 2.6;
/// Distance of the two lines from the middle of the row in text sizes.
const NAME_RISE: f32 = 0.68;
const DETAIL_DROP: f32 = 0.71;
const DETAIL_SMALLER: f32 = 1.5;
const MIN_DETAIL: f32 = 9.0;

const EMPTY_HEIGHT: f32 = 152.0;
const EMPTY_CIRCLE: f32 = 22.0;
const EMPTY_ICON: f32 = 23.0;
/// Places of the picture and the two texts relative to the middle.
const EMPTY_ICON_RISE: f32 = 32.0;
const EMPTY_TITLE_DROP: f32 = 10.0;
const EMPTY_DETAIL_DROP: f32 = 26.0;
const EMPTY_TITLE_LARGER: f32 = 2.0;
const TITLE_WEIGHT: f32 = 600.0;

/// The middle and the swing of the pulse of a skeleton between surface and border.
const SKELETON_SHADE: f32 = 0.6;
const SKELETON_SWING: f32 = 0.38;

/// Shift-click to add a secondary sort. Click a single column three times to clear.
#[must_use]
pub struct SortHeader<'a, K> {
    key: Id,
    column: K,
    label: &'a str,
    order: &'a mut Sort<K>,
    width: Option<f32>,
}
impl<'a, K> SortHeader<'a, K> {
    pub fn new(key: impl Hash + Debug, column: K, label: &'a str, order: &'a mut Sort<K>) -> Self {
        Self {
            key: Id::unique(key),
            column,
            label,
            order,
            width: None,
        }
    }
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }
}
impl<K: Eq + Hash + Debug + Clone> Widget for SortHeader<'_, K> {
    fn ui(self, ui: &mut Ui) -> Response {
        let t = Tokens::current(ui);
        let r = reserve(ui, self.width, t.height * HEADER_HEIGHT);
        let mut response = press(
            ui,
            ui.make_persistent_id(("sort", self.key, &self.column)),
            r,
            true,
        );
        if response.clicked() {
            self.order
                .cycle(self.column.clone(), ui.input(|i| i.modifiers.shift));
            response.mark_changed();
        }
        let state = self.order.direction(&self.column);
        response.widget_info(|| WidgetInfo::labeled(Role::Button, ui.is_enabled(), self.label));
        // The reader names the order itself, in the language of the user.
        if let Some(direction) = state {
            ui.ctx().accesskit_node_builder(response.id, |node| {
                node.set_sort_direction(match direction {
                    Direction::Ascending => SortDirection::Ascending,
                    Direction::Descending => SortDirection::Descending,
                });
            });
        }
        let p = ui.painter().with_clip_rect(r.intersect(ui.clip_rect()));
        let color = if state.is_some() {
            t.accent
        } else if response.hovered() {
            t.ink
        } else {
            t.muted
        };
        let multiple = self.order.columns().len() > 1 && state.is_some();
        let size = (t.font_size - SMALLER).max(MIN_FONT);
        let label = text(self.label)
            .size(size)
            .weight(HEADER_WEIGHT)
            .width((r.width() - if multiple { PRIORITY_ROOM } else { SORT_ROOM }).max(0.0))
            .color(color)
            .at(&p, r.left_center(), Align2::LEFT_CENTER);
        let anchor = label.right_center() + vec2(SORT_GAP, 0.0);
        let arrow = |sign: f32, offset: f32| {
            let [half, height] = SORT_ARROW;
            chevron(
                &p,
                anchor + vec2(0.0, offset),
                vec2(0.0, -sign * height),
                vec2(half, 0.0),
                Stroke::new(SORT_STROKE, color),
            );
        };
        match state {
            Some(Direction::Ascending) => arrow(1.0, 0.0),
            Some(Direction::Descending) => arrow(-1.0, 0.0),
            None => {
                arrow(1.0, -SORT_SPREAD);
                arrow(-1.0, SORT_SPREAD);
            }
        }
        if multiple
            && let Some(n) = self
                .order
                .columns()
                .iter()
                .position(|(k, _)| *k == self.column)
        {
            text(&(n + 1).to_string())
                .size(PRIORITY_SIZE)
                .color(color)
                .at(&p, anchor + vec2(PRIORITY_GAP, 0.0), Align2::LEFT_CENTER);
        }
        focus(ui, &response, HEADER_RADIUS);
        response
    }
}

/// Displays the current range and previous/next actions. Labels are localizable.
#[must_use]
pub struct Pagination<'a> {
    key: Id,
    page: &'a mut Page,
    total: usize,
    labels: [&'a str; 2],
}
impl<'a> Pagination<'a> {
    pub fn new(key: impl Hash + Debug, page: &'a mut Page, total: usize) -> Self {
        Self {
            key: Id::unique(key),
            page,
            total,
            labels: ["Previous page", "Next page"],
        }
    }
    pub fn labels(mut self, prev: &'a str, next: &'a str) -> Self {
        self.labels = [prev, next];
        self
    }
}
impl Widget for Pagination<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let t = Tokens::current(ui);
        let area = reserve(ui, None, t.height);
        let id = ui.make_persistent_id(("pages", self.key));
        let p = ui.painter().with_clip_rect(area.intersect(ui.clip_rect()));
        let old = self.page.index();
        self.page.go_to(old, self.total);
        let mut response = ui.interact(area, id, Sense::hover());
        let side = (t.height * PAGE_BUTTON).min(area.width() * PAGE_BUTTON_SHARE);
        let gap = t.gap.min(area.width() * PAGE_GAP_SHARE);
        for i in 0..2 {
            let c = area.right_center() - vec2(side * 0.5 + (1 - i) as f32 * (side + gap), 0.0);
            let r = Rect::from_center_size(c, vec2(side, side));
            let enabled = ui.is_enabled()
                && if i == 0 {
                    self.page.index() > 0
                } else {
                    self.page.index() + 1 < self.page.count(self.total)
                };
            let item = press(ui, id.with(i), r, enabled);
            item.widget_info(|| WidgetInfo::labeled(Role::Button, enabled, self.labels[i]));
            if enabled && item.clicked() {
                let next = if i == 0 {
                    self.page.index() - 1
                } else {
                    self.page.index() + 1
                };
                self.page.go_to(next, self.total);
            }
            crate::plate(ui, &item, t.radius, t.surface);
            let k = if i == 0 { -1.0 } else { 1.0 };
            let color = if enabled {
                t.ink
            } else {
                t.muted.gamma_multiply(DISABLED)
            };
            let [length, half] = PAGE_ARROW;
            let stroke = Stroke::new(PAGE_STROKE, color);
            chevron(&p, c, vec2(k * length, 0.0), vec2(0.0, half), stroke);
            response = response.union(item.on_hover_text(self.labels[i]));
        }
        let range = self.page.range(self.total);
        let caption = if self.total == 0 {
            "0 / 0".into()
        } else {
            format!("{}–{} / {}", range.start + 1, range.end, self.total)
        };
        text(&caption)
            .size(t.font_size)
            .color(t.muted)
            .width((area.width() - 2.0 * (side + gap)).max(0.0))
            .at(&p, area.left_center(), Align2::LEFT_CENTER);
        if old != self.page.index() {
            response.mark_changed();
        }
        response
    }
}

/// A fixed-height, virtualized list. The row callback receives a stable per-record UI scope.
#[must_use]
pub struct VirtualList {
    id: Id,
    height: f32,
    row_height: f32,
}
impl VirtualList {
    pub fn new(key: impl Hash + Debug, height: f32, row_height: f32) -> Self {
        Self {
            id: Id::unique(key),
            height: height.max(1.0),
            row_height: row_height.max(1.0),
        }
    }
    pub fn show<T, K: Hash + Debug>(
        self,
        ui: &mut Ui,
        items: &[T],
        key: impl Fn(&T) -> K,
        mut row: impl FnMut(&mut Ui, &T),
    ) {
        egui::ScrollArea::vertical()
            .id_salt(self.id)
            .max_height(self.height)
            .show_rows(ui, self.row_height, items.len(), |ui, range| {
                for item in &items[range] {
                    let area = reserve(ui, None, self.row_height);
                    let mut child = ui.new_child(
                        egui::UiBuilder::new()
                            .id_salt((self.id, key(item)))
                            .max_rect(area),
                    );
                    child.set_clip_rect(area.intersect(ui.clip_rect()));
                    row(&mut child, item);
                }
            });
    }
}

/// Avatar, title and subtitle. The row owner can add its own selection behavior.
#[must_use]
pub struct Identity<'a> {
    avatar: Avatar<'a>,
    detail: &'a str,
    height: f32,
}
impl<'a> Identity<'a> {
    pub fn new(avatar: Avatar<'a>, detail: &'a str) -> Self {
        Self {
            avatar,
            detail,
            height: IDENTITY_HEIGHT,
        }
    }
    pub fn height(mut self, height: f32) -> Self {
        self.height = height.max(1.0);
        self
    }
}
impl Widget for Identity<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let t = Tokens::current(ui);
        let area = reserve(ui, None, self.height);
        let response = ui.interact(area, ui.auto_id_with("identity"), Sense::hover());
        let p = ui.painter().with_clip_rect(area.intersect(ui.clip_rect()));
        let d = (self.height * PORTRAIT).min(area.width()).min(MAX_PORTRAIT);
        let avatar = Rect::from_center_size(area.left_center() + vec2(d / 2.0, 0.0), vec2(d, d));
        self.avatar.paint(ui, avatar);
        let width = (area.width() - d - t.gap).max(0.0);
        let anchor = avatar.right_center() + vec2(t.gap, 0.0);
        let two = !self.detail.is_empty() && self.height >= TWO_LINES * t.font_size;
        text(self.avatar.name())
            .size(t.font_size)
            .weight(TITLE_WEIGHT)
            .color(t.ink)
            .width(width)
            .at(
                &p,
                anchor - vec2(0.0, if two { t.font_size * NAME_RISE } else { 0.0 }),
                Align2::LEFT_CENTER,
            );
        if two {
            text(self.detail)
                .size((t.font_size - DETAIL_SMALLER).max(MIN_DETAIL))
                .color(t.muted)
                .width(width)
                .at(
                    &p,
                    anchor + vec2(0.0, t.font_size * DETAIL_DROP),
                    Align2::LEFT_CENTER,
                );
        }
        response.widget_info(|| {
            WidgetInfo::labeled(
                Role::Label,
                ui.is_enabled(),
                format!("{} {}", self.avatar.name(), self.detail),
            )
        });
        response
    }
}

#[must_use]
pub struct EmptyState<'a> {
    title: &'a str,
    detail: &'a str,
    symbol: Icon,
    height: f32,
}
impl<'a> EmptyState<'a> {
    pub fn new(title: &'a str, detail: &'a str) -> Self {
        Self {
            title,
            detail,
            symbol: Icon::Folder,
            height: EMPTY_HEIGHT,
        }
    }
    pub fn icon(mut self, symbol: Icon) -> Self {
        self.symbol = symbol;
        self
    }
    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }
}
impl Widget for EmptyState<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let t = Tokens::current(ui);
        let r = reserve(ui, None, self.height);
        let p = ui.painter().with_clip_rect(r.intersect(ui.clip_rect()));
        let center = r.center();
        let at = center - vec2(0.0, EMPTY_ICON_RISE);
        p.circle_filled(at, EMPTY_CIRCLE, t.surface);
        icon(&p, self.symbol, at, EMPTY_ICON, t.accent);
        text(self.title)
            .size(t.font_size + EMPTY_TITLE_LARGER)
            .weight(TITLE_WEIGHT)
            .color(t.ink)
            .width(r.width())
            .at(
                &p,
                center + vec2(0.0, EMPTY_TITLE_DROP),
                Align2::CENTER_CENTER,
            );
        text(self.detail)
            .size(t.font_size - SMALLER)
            .color(t.muted)
            .width(r.width())
            .rows(2)
            .at(
                &p,
                center + vec2(0.0, EMPTY_DETAIL_DROP),
                Align2::CENTER_TOP,
            );
        let response = ui.interact(r, ui.auto_id_with("empty"), Sense::hover());
        response.widget_info(|| {
            WidgetInfo::labeled(
                Role::Label,
                ui.is_enabled(),
                format!("{} {}", self.title, self.detail),
            )
        });
        response
    }
}

/// Placeholder with a low-contrast pulse. Respects Motion::OFF and clipping.
#[must_use]
pub struct Skeleton {
    height: f32,
    width: Option<f32>,
    radius: Option<u8>,
}
impl Skeleton {
    pub fn new(height: f32) -> Self {
        Self {
            height,
            width: None,
            radius: None,
        }
    }
    pub fn width(mut self, n: f32) -> Self {
        self.width = Some(n);
        self
    }
    pub fn radius(mut self, r: u8) -> Self {
        self.radius = Some(r);
        self
    }
}
impl Widget for Skeleton {
    fn ui(self, ui: &mut Ui) -> Response {
        let r = reserve(ui, self.width, self.height);
        if ui.is_rect_visible(r) {
            let t = Tokens::current(ui);
            let swing = Pulse::visible(ui)
                .map_or(0.0, |pulse| pulse.depth * pulse.angle(ui, SLOW_FRAME).sin());
            let strength = SKELETON_SHADE + SKELETON_SWING * swing;
            ui.painter().rect_filled(
                r,
                self.radius.unwrap_or(t.radius),
                t.surface.lerp_to_gamma(t.border, strength),
            );
        }
        ui.interact(r, ui.auto_id_with("skeleton"), Sense::hover())
    }
}
