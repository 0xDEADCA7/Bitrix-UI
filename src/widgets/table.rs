use super::{SortHeader, Tokens, VirtualList, reserve};
use crate::{Sort, text};
use egui::{Align2, Id, Rect, Stroke, Ui, UiBuilder, vec2};
use std::{fmt::Debug, hash::Hash};

/// Relative column widths are recomputed after hiding optional columns.
#[derive(Clone, Copy, Debug)]
pub struct Column<'a, K> {
    pub key: K,
    pub label: &'a str,
    pub weight: f32,
    pub hide_below: f32,
    pub sortable: bool,
}
impl<'a, K> Column<'a, K> {
    pub fn new(key: K, label: &'a str) -> Self {
        Self {
            key,
            label,
            weight: 1.0,
            hide_below: 0.0,
            sortable: true,
        }
    }
    pub fn weight(mut self, weight: f32) -> Self {
        self.weight = weight;
        self
    }
    pub fn hide_below(mut self, width: f32) -> Self {
        self.hide_below = width;
        self
    }
    pub fn unsortable(mut self) -> Self {
        self.sortable = false;
        self
    }
}

/// A reusable layout for an independently controlled header and virtualized body.
/// Build rows after header changes, or supply cached or remotely sorted rows directly.
#[must_use]
pub struct Table<'a, K> {
    id: Id,
    columns: &'a [Column<'a, K>],
    height: f32,
    row_height: f32,
}
impl<'a, K: Eq + Hash + Debug + Clone> Table<'a, K> {
    pub fn new(key: impl Hash + Debug, columns: &'a [Column<'a, K>]) -> Self {
        Self {
            id: Id::unique(key),
            columns,
            height: 320.0,
            row_height: 44.0,
        }
    }
    pub fn height(mut self, height: f32) -> Self {
        self.height = height.max(1.0);
        self
    }
    pub fn row_height(mut self, height: f32) -> Self {
        self.row_height = height.max(1.0);
        self
    }

    fn layout(&self, width: f32) -> Vec<(&Column<'a, K>, f32, f32)> {
        let visible = || {
            self.columns
                .iter()
                .filter(|c| c.hide_below <= width && c.weight.is_finite() && c.weight > 0.0)
        };
        let total: f64 = visible().map(|c| f64::from(c.weight)).sum();
        let mut x = 0.0;
        visible()
            .map(|c| {
                let span = width * (f64::from(c.weight) / total) as f32;
                let left = x;
                x += span;
                (c, left, span)
            })
            .collect()
    }

    pub fn header(&self, ui: &mut Ui, sort: &mut Sort<K>) -> bool {
        let t = Tokens::current(ui);
        let r = reserve(ui, None, t.height);
        let mut changed = false;
        for (c, left, width) in self.layout(r.width()) {
            let slot = Rect::from_min_size(r.min + vec2(left, 0.0), vec2(width, r.height()));
            if c.sortable {
                let header = SortHeader::new(self.id, c.key.clone(), c.label, sort);
                changed |= ui.place(slot, header).changed();
            } else {
                text(c.label)
                    .color(t.muted)
                    .width(width)
                    .size(t.font_size)
                    .at(ui.painter(), slot.left_center(), Align2::LEFT_CENTER);
            }
        }
        ui.painter().line_segment(
            [r.left_bottom(), r.right_bottom()],
            Stroke::new(1.0, t.border),
        );
        changed
    }

    /// The row key must refer to the record, independent of order or visible index.
    /// Each cell gets its own clipped UI and may contain interactive controls.
    pub fn body<T, R: Hash + Debug>(
        &self,
        ui: &mut Ui,
        rows: &[T],
        key: impl Fn(&T) -> R,
        mut cell: impl FnMut(&mut Ui, &K, &T),
    ) {
        let tokens = Tokens::current(ui);
        let layout = self.layout(ui.available_width());
        VirtualList::new(self.id, self.height, self.row_height).show(ui, rows, key, |ui, item| {
            let r = ui.max_rect();
            if ui.rect_contains_pointer(r) {
                ui.painter().rect_filled(r, tokens.radius, tokens.surface);
            }
            for (column, left, width) in &layout {
                let slot = Rect::from_min_size(
                    r.min + vec2(*left, 0.0),
                    vec2((*width - tokens.gap).max(0.0), r.height()),
                );
                if !slot.is_positive() {
                    continue;
                }
                let mut child = ui.new_child(UiBuilder::new().id_salt(&column.key).max_rect(slot));
                child.set_clip_rect(slot.intersect(ui.clip_rect()));
                cell(&mut child, &column.key, item);
            }
        });
    }
}
