use super::{Menu, Tokens, press, reserve};
use crate::input::capture_arrows;
use crate::paint::{SEGMENT_INSET, chevron, segment_focus, segment_label};
use crate::{Control, ControlStyle, Effects, Text, Theme, focus, hit, text};
use egui::{Align2, Id, Key, Rect, Response, Role, Sense, Stroke, Ui, Widget, WidgetInfo, vec2};
use std::{borrow::Cow, fmt::Debug, hash::Hash};

/// Plain tabs look like the header of Bitrix Shift.
const PLAIN_FONT: f32 = 15.0;
const PLAIN_WEIGHT: f32 = 500.0;
const PLAIN_GAP: f32 = 20.0;
/// How far the clickable area of a plain tab goes beyond its word.
const PLAIN_PADDING: f32 = 8.0;
const PLAIN_RADIUS: u8 = 10;
/// The arrow of folded tabs: half of its size and the gap before it.
const ARROW: [f32; 2] = [5.0, 2.5];
const ARROW_STROKE: f32 = 1.7;
const ARROW_GAP: f32 = 10.0;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TabVariant {
    Underline,
    #[default]
    Segmented,
    /// Words without a bar, for the header of a [`WindowFrame`](crate::WindowFrame). They take
    /// only the width they need. Without enough room they fold into one button with a menu.
    Plain,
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

    fn words(&self) -> Cow<'a, str> {
        match self.count {
            Some(n) => Cow::Owned(format!("{}  {n}", self.label)),
            None => Cow::Borrowed(self.label),
        }
    }
}

fn plain(words: &str) -> Text<'_> {
    text(words).size(PLAIN_FONT).weight(PLAIN_WEIGHT)
}

fn plain_width<K>(ui: &Ui, item: &Tab<'_, K>) -> f32 {
    plain(&item.words()).measure(ui.painter()).x.ceil()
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
        let mut width = self.width;
        if self.variant == TabVariant::Plain {
            let words: f32 = self.items.iter().map(|item| plain_width(ui, item)).sum();
            let gaps = PLAIN_GAP * self.items.len().saturating_sub(1) as f32;
            if words + gaps > ui.available_width() {
                return folded(ui, self.key, self.items, self.selected);
            }
            width = Some(words + gaps);
        }
        let r = reserve(ui, width, tokens.height);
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

/// The current tab and an arrow. A click opens the list of all tabs. Any choice from the list,
/// even of the current tab, marks the response as changed.
fn folded<K: Eq + Clone>(ui: &mut Ui, key: Id, items: &[Tab<'_, K>], value: &mut K) -> Response {
    let tokens = Tokens::current(ui);
    let current = items.iter().find(|item| item.value == *value);
    let Some(shown) = current.or(items.first()) else {
        return reserve_response(ui, 0.0, tokens.height);
    };
    let words = shown.words();
    let title = plain(&words).color(if current.is_some() {
        tokens.ink
    } else {
        tokens.muted
    });
    let arrow = ARROW_GAP + 2.0 * ARROW[0];
    let mut group = reserve_response(ui, plain_width(ui, shown) + arrow, tokens.height);
    let r = group.rect;
    let button = hit(ui, ("folded-tabs", key), r, &words, true);
    let title = title.width((r.width() - arrow).max(0.0));
    title.at(ui.painter(), r.left_center(), Align2::LEFT_CENTER);
    let [half, height] = ARROW;
    chevron(
        ui.painter(),
        r.right_center() - vec2(half, 0.0),
        vec2(0.0, height),
        vec2(half, 0.0),
        Stroke::new(ARROW_STROKE, tokens.muted),
    );
    focus(ui, &button, PLAIN_RADIUS);
    let active: Vec<_> = items.iter().filter(|item| item.enabled).collect();
    let words: Vec<_> = active.iter().map(|item| item.words()).collect();
    let words: Vec<_> = words.iter().map(|words| &**words).collect();
    if let Some(index) = Menu::new(&words).on_click().show(ui, &button) {
        *value = active[index].value.clone();
        group.mark_changed();
    }
    group
}

fn reserve_response(ui: &mut Ui, width: f32, height: f32) -> Response {
    let size = vec2(width.min(ui.available_width()).max(0.0), height);
    ui.allocate_exact_size(size, Sense::hover()).1
}

impl Control {
    /// Segmented tabs. Use [`Tabs`] for the underline variant.
    pub fn tabs(self, ui: &Ui, labels: &[&str], selected: &mut usize) -> bool {
        let items: Vec<_> = labels
            .iter()
            .enumerate()
            .map(|(i, &s)| Tab::new(i, s))
            .collect();
        let bar = Bar {
            r: self.area,
            id: self.id(ui, "tabs"),
            variant: TabVariant::default(),
            manual: false,
            style: self.style,
            enabled: self.enabled,
        };
        bar.show(ui, &items, selected).changed()
    }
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
        let is_plain = self.variant == TabVariant::Plain;
        let places: Vec<_> = if is_plain {
            let mut left = r.left();
            let place = |item| {
                let word = Rect::from_x_y_ranges(left..=left + plain_width(ui, item), r.y_range());
                left = word.right() + PLAIN_GAP;
                word.expand2(vec2(PLAIN_PADDING, 0.0))
            };
            items.iter().map(place).collect()
        } else {
            (0..items.len()).map(|index| rect(index as f32)).collect()
        };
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
                ui.interact(places[i], item_id, Sense::CLICK)
                    .on_hover_cursor(egui::CursorIcon::PointingHand)
            } else {
                press(ui, item_id, places[i], active)
            };
            if active && response.clicked() {
                response.request_focus();
                next = Some(i);
            }
            if active && response.has_focus() {
                capture_arrows(ui, response.id);
                let target = keyboard_target(ui, items, i);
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
        } else if !is_plain {
            p.line_segment([r.left_bottom(), r.right_bottom()], Stroke::new(1.0, fill));
        }
        let mut indicator = None;
        let current = items.iter().position(|item| item.value == *value);
        if let Some(index) = current.filter(|_| !is_plain) {
            let time = Theme::current(ui.ctx()).motion.toggle;
            let duration = crate::theme::duration(time, style.duration);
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
            } else if is_plain {
                let effect = Effects::current(ui.ctx()).toggle;
                let time = Theme::current(ui.ctx()).motion.toggle;
                let is_bright = selected || response.hovered();
                let part = effect.toggle(ui.ctx(), response.id.with("ink"), is_bright, time);
                tokens.muted.lerp_to_gamma(tokens.ink, part)
            } else if selected && !segmented {
                accent
            } else if response.hovered() {
                ink
            } else {
                tokens.muted
            };
            let area = places[i];
            let label = item.words();
            let title = if is_plain {
                plain(&label).color(color).width(area.width())
            } else if segmented {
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
                match self.variant {
                    TabVariant::Segmented => style.radius.saturating_sub(SEGMENT_INSET),
                    TabVariant::Underline => style.radius,
                    TabVariant::Plain => PLAIN_RADIUS,
                },
            );
            group = group.union(response);
        }
        group
    }
}

fn keyboard_target<K>(ui: &Ui, items: &[Tab<'_, K>], i: usize) -> Option<usize> {
    ui.input_mut(|input| {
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
    })
}
