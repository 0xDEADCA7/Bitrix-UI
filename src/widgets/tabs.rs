use super::{Tokens, press, reserve};
use crate::buttons::{SEGMENT_INSET, segment_focus, segment_label};
use crate::{ControlStyle, Effects, Theme, text};
use egui::{Align2, Id, Key, Rect, Response, Role, Sense, Stroke, Ui, Widget, WidgetInfo, vec2};
use std::{fmt::Debug, hash::Hash};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TabVariant {
    Underline,
    #[default]
    Segmented,
}

#[derive(Clone, Copy, Debug)]
pub struct Tab<'a, K> {
    pub value: K,
    pub label: &'a str,
    pub enabled: bool,
    pub count: Option<usize>,
}
impl<'a, K> Tab<'a, K> {
    pub fn new(value: K, label: &'a str) -> Self {
        Self {
            value,
            label,
            enabled: true,
            count: None,
        }
    }
    pub fn disabled(mut self) -> Self {
        self.enabled = false;
        self
    }
    pub fn count(mut self, n: usize) -> Self {
        self.count = Some(n);
        self
    }
}

/// Borrow a typed selection. Tab values must be unique within the group.
#[must_use]
pub struct Tabs<'a, K> {
    key: Id,
    items: &'a [Tab<'a, K>],
    selected: &'a mut K,
    variant: TabVariant,
    manual: bool,
    width: Option<f32>,
}
impl<'a, K> Tabs<'a, K> {
    pub fn new(key: impl Hash + Debug, items: &'a [Tab<'a, K>], selected: &'a mut K) -> Self {
        Self {
            key: Id::unique(key),
            items,
            selected,
            variant: TabVariant::default(),
            manual: false,
            width: None,
        }
    }
    pub fn variant(mut self, v: TabVariant) -> Self {
        self.variant = v;
        self
    }
    /// Arrow keys move focus. Space or Enter commits the selection.
    pub fn manual(mut self, value: bool) -> Self {
        self.manual = value;
        self
    }
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }
}

impl<K: Eq + Hash + Debug + Clone> Widget for Tabs<'_, K> {
    fn ui(self, ui: &mut Ui) -> Response {
        let tokens = Tokens::current(ui);
        let style = tokens.control_style();
        let r = reserve(ui, self.width, tokens.height);
        let id = ui.make_persistent_id(("tab-bar", self.key));
        Bar {
            r,
            id,
            variant: self.variant,
            manual: self.manual,
            style,
            enabled: true,
        }
        .show(ui, self.items, self.selected)
    }
}

pub(crate) fn indexed_tabs(
    ui: &Ui,
    id: Id,
    r: Rect,
    labels: &[&str],
    selected: &mut usize,
    style: ControlStyle,
    enabled: bool,
) -> bool {
    let items = labels
        .iter()
        .enumerate()
        .map(|(i, &s)| Tab::new(i, s))
        .collect::<Vec<_>>();
    Bar {
        r,
        id,
        variant: TabVariant::default(),
        manual: false,
        style,
        enabled,
    }
    .show(ui, &items, selected)
    .changed()
}

struct Bar {
    r: Rect,
    id: Id,
    variant: TabVariant,
    manual: bool,
    style: ControlStyle,
    enabled: bool,
}
impl Bar {
    fn show<K: Eq + Clone + Hash + Debug>(
        &self,
        ui: &Ui,
        items: &[Tab<'_, K>],
        value: &mut K,
    ) -> Response {
        let (r, id, style) = (self.r, self.id, self.style);
        let mut group = ui.interact(r, id, Sense::hover());
        if items.is_empty() || !r.is_positive() {
            return group;
        }
        let tokens = Tokens::current(ui);
        let accent = style.accent.unwrap_or(tokens.accent);
        let ink = style.ink.unwrap_or(tokens.ink);
        let fill = style.fill.unwrap_or(tokens.border);
        let segmented = self.variant == TabVariant::Segmented;
        let bounds = if segmented {
            r.shrink(
                (SEGMENT_INSET as f32)
                    .min(r.width() * 0.1)
                    .min(r.height() * 0.1),
            )
        } else {
            r
        };
        let w = bounds.width() / items.len() as f32;
        let rect =
            |x: f32| Rect::from_min_size(bounds.min + vec2(w * x, 0.0), vec2(w, bounds.height()));
        let enabled = self.enabled && ui.is_enabled();
        // The tab strip is a single Tab stop. Arrows move between enabled values.
        let focused = ui.memory(|m| m.focused());
        let stop = items
            .iter()
            .position(|tab| tab.enabled && Some(id.with(&tab.value)) == focused)
            .or_else(|| {
                items
                    .iter()
                    .position(|tab| tab.enabled && tab.value == *value)
            })
            .or_else(|| items.iter().position(|tab| tab.enabled));
        let mut cells = Vec::with_capacity(items.len());
        let mut next = None;
        for (i, item) in items.iter().enumerate() {
            let active = enabled && item.enabled;
            let item_id = id.with(&item.value);
            let response = if active && Some(i) != stop && !ui.memory(|m| m.has_focus(item_id)) {
                ui.interact(rect(i as f32), item_id, Sense::CLICK)
                    .on_hover_cursor(egui::CursorIcon::PointingHand)
            } else {
                press(ui, item_id, rect(i as f32), active)
            };
            if active && response.clicked() {
                response.request_focus();
                next = Some(i);
            }
            if active && response.has_focus() {
                ui.memory_mut(|m| {
                    m.set_focus_lock_filter(
                        response.id,
                        egui::EventFilter {
                            horizontal_arrows: true,
                            ..Default::default()
                        },
                    )
                });
                let target = ui.input_mut(|input| {
                    let mut pressed = |k| input.consume_key(egui::Modifiers::NONE, k);
                    let n = items.len();
                    if pressed(Key::Home) {
                        items.iter().position(|t| t.enabled)
                    } else if pressed(Key::End) {
                        items.iter().rposition(|t| t.enabled)
                    } else {
                        let left = pressed(Key::ArrowLeft);
                        if !left && !pressed(Key::ArrowRight) {
                            return None;
                        }
                        (1..=n)
                            .map(|d| if left { (i + n - d) % n } else { (i + d) % n })
                            .find(|&j| items[j].enabled)
                    }
                });
                if let Some(j) = target {
                    ui.memory_mut(|m| m.request_focus(id.with(&items[j].value)));
                    if !self.manual {
                        next = Some(j);
                    }
                }
            }
            cells.push(response);
        }
        if let Some(i) = next
            && items[i].value != *value
        {
            *value = items[i].value.clone();
            group.mark_changed();
        }
        let p = ui.painter();
        if segmented {
            p.rect_filled(r, style.radius, fill);
        } else {
            p.line_segment([r.left_bottom(), r.right_bottom()], Stroke::new(1.0, fill));
        }
        let mut indicator = None;
        if let Some(index) = items.iter().position(|item| item.value == *value) {
            let time = Theme::current(ui.ctx()).motion.toggle;
            let duration = if time <= 0.0 {
                0.0
            } else {
                style.duration.unwrap_or(time)
            };
            let offset = style
                .easing
                .unwrap_or_else(|| Effects::current(ui.ctx()).toggle)
                .value(ui.ctx(), id.with("indicator"), index as f32, duration)
                .clamp(0.0, (items.len() - 1) as f32);
            let area = rect(offset);
            if segmented {
                indicator = Some(offset);
                p.rect_filled(area, style.radius.saturating_sub(SEGMENT_INSET), accent);
            } else {
                let pad = style.gap.clamp(0.0, w * 0.4);
                p.rect_filled(
                    Rect::from_min_size(
                        area.left_bottom() + vec2(pad, -3.0),
                        vec2(w - pad * 2.0, 3.0),
                    ),
                    style.radius,
                    accent,
                );
            }
        }
        for (i, (item, response)) in items.iter().zip(cells).enumerate() {
            let selected = item.value == *value;
            let active = enabled && item.enabled;
            response.widget_info(|| WidgetInfo::selected(Role::Tab, active, selected, item.label));
            let color = if !active {
                tokens.muted.gamma_multiply(0.55)
            } else if selected && !segmented {
                accent
            } else if response.hovered() {
                ink
            } else {
                tokens.muted
            };
            let area = rect(i as f32);
            let label = if let Some(n) = item.count {
                std::borrow::Cow::Owned(format!("{}  {n}", item.label))
            } else {
                std::borrow::Cow::Borrowed(item.label)
            };
            let title = if segmented {
                let near = indicator.map_or(0.0, |x| (1.0 - (x - i as f32).abs()).max(0.0));
                segment_label(&label, style.size, w, color, tokens.background, near)
            } else {
                text(&label)
                    .size(style.size)
                    .weight(if selected { 600.0 } else { 450.0 })
                    .color(color)
                    .width((w - 8.0).max(0.0))
            };
            title.at(
                &p.with_clip_rect(area.intersect(ui.clip_rect())),
                area.center(),
                Align2::CENTER_CENTER,
            );
            segment_focus(
                ui,
                &response,
                if segmented {
                    style.radius.saturating_sub(SEGMENT_INSET)
                } else {
                    style.radius
                },
            );
            group = group.union(response);
        }
        group
    }
}
