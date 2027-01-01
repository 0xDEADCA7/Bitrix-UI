//! PIN entry and keypad from Bitrix Shift. The application owns the code and validation.
use super::{Tokens, press, reserve};
use crate::{FULL, Icon, PinStyle, Theme, icon, plate, text};
use egui::{
    Align2, Color32, Event, Id, Key, PointerButton, Rect, Response, Role, Ui, Widget, WidgetInfo,
    vec2,
};
use std::{fmt::Debug, hash::Hash};

/// Heights of the parts of the screen at the full width of 392.
const HEADER_HEIGHT: f32 = 99.;
const CELLS_HEIGHT: f32 = 58.;
const SPACING: f32 = 80.;
/// The heading: the left edge, the middles of its two lines, their sizes and weight.
const HEADER_INDENT: f32 = 4.;
const TITLE_MIDDLE: f32 = 34.;
const HINT_MIDDLE: f32 = 63.;
const TITLE_SIZE: f32 = 28.;
const TITLE_WEIGHT: f32 = 600.;
const HINT_SIZE: f32 = 15.;
const CANCEL_WEIGHT: f32 = 500.;
/// The longest code that fits as separate cells.
const MAX_DIGITS: usize = 64;

/// Strings used for drawing and accessibility. No code is included in widget metadata.
#[derive(Clone, Copy, Debug)]
pub struct PinLabels<'a> {
    pub title: &'a str,
    pub hint: &'a str,
    pub busy: &'a str,
    pub cancel: &'a str,
    pub backspace: &'a str,
}

impl Default for PinLabels<'_> {
    fn default() -> Self {
        Self {
            title: "Enter the PIN code",
            hint: "The sender knows it",
            busy: "Checking",
            cancel: "Cancel",
            backspace: "Delete",
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct KeypadStyle {
    pub row_height: f32,
    pub gap: f32,
    pub radius: u8,
    pub digit_size: f32,
    pub digit_weight: f32,
    pub icon_size: f32,
}

impl Default for KeypadStyle {
    fn default() -> Self {
        Self {
            row_height: 86.,
            gap: 12.,
            radius: 24,
            digit_size: 28.,
            digit_weight: 500.,
            icon_size: 28.,
        }
    }
}

impl KeypadStyle {
    pub fn height(self) -> f32 {
        4. * self.row_height.max(1.) + 3. * self.gap.max(0.)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeypadAction {
    Digit(char),
    Backspace,
    Cancel,
}

pub struct KeypadResponse {
    pub response: Response,
    pub action: Option<KeypadAction>,
    focused: bool,
    lost_focus: bool,
    pointer: bool,
}

/// Standalone 3 × 4 keypad. The caller decides what to do with the action.
#[must_use]
pub struct NumericKeypad<'a> {
    key: Id,
    width: f32,
    labels: PinLabels<'a>,
    style: KeypadStyle,
    busy: bool,
}

impl<'a> NumericKeypad<'a> {
    pub fn new(key: impl Hash + Debug) -> Self {
        Self {
            key: Id::unique(key),
            width: FULL,
            labels: PinLabels::default(),
            style: KeypadStyle::default(),
            busy: false,
        }
    }
    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }
    pub fn labels(mut self, labels: PinLabels<'a>) -> Self {
        self.labels = labels;
        self
    }
    pub fn style(mut self, style: KeypadStyle) -> Self {
        self.style = style;
        self
    }
    /// Block edits while leaving Cancel available.
    pub fn busy(mut self, busy: bool) -> Self {
        self.busy = busy;
        self
    }
    pub fn show(self, ui: &mut Ui) -> KeypadResponse {
        let w = self.width.min(ui.available_width()).max(0.);
        let area = reserve(ui, Some(w), self.style.height() * scale(w));
        self.draw(ui, area)
    }

    fn draw(&self, ui: &Ui, area: Rect) -> KeypadResponse {
        use KeypadAction::*;
        let id = ui.make_persistent_id(("bitrix-keypad", self.key));
        let mut out = KeypadResponse {
            response: ui.interact(area, id, egui::Sense::hover()),
            action: None,
            focused: false,
            lost_focus: false,
            pointer: false,
        };
        if !area.is_positive() {
            return out;
        }
        let t = Tokens::current(ui);
        let k = scale(area.width());
        let gap = self.style.gap.max(0.) * k;
        let dx = gap.min(area.width() / 4.);
        let w = (area.width() - 2. * dx) / 3.;
        let h = self.style.row_height.max(1.) * k;
        let radius = (self.style.radius as f32 * k).round() as u8;
        let digit_size = (self.style.digit_size * k).clamp(0., h.min(w));
        let keys = [
            (Digit('1'), "1"),
            (Digit('2'), "2"),
            (Digit('3'), "3"),
            (Digit('4'), "4"),
            (Digit('5'), "5"),
            (Digit('6'), "6"),
            (Digit('7'), "7"),
            (Digit('8'), "8"),
            (Digit('9'), "9"),
            (Cancel, self.labels.cancel),
            (Digit('0'), "0"),
            (Backspace, self.labels.backspace),
        ];
        for (i, (action, label)) in keys.into_iter().enumerate() {
            let origin = area.min + vec2((i % 3) as f32 * (w + dx), (i / 3) as f32 * (h + gap));
            let r = Rect::from_min_size(origin, vec2(w, h));
            let enabled = !self.busy || action == Cancel;
            let response = press(ui, id.with(i), r, enabled);
            response.widget_info(|| {
                WidgetInfo::labeled(Role::Button, enabled && ui.is_enabled(), label)
            });
            let fill = if matches!(action, Digit(_)) {
                t.surface
            } else {
                Color32::TRANSPARENT
            };
            plate(ui, &response, radius, fill);
            match action {
                Backspace => icon(
                    ui.painter(),
                    Icon::Back,
                    r.center(),
                    (self.style.icon_size * k).clamp(0., h.min(w)),
                    t.ink,
                ),
                Cancel => {
                    text(label)
                        .size((HINT_SIZE * k).min(h))
                        .weight(CANCEL_WEIGHT)
                        .color(t.muted)
                        .width(w)
                        .at(ui.painter(), r.center(), Align2::CENTER_CENTER);
                }
                Digit(_) => {
                    text(label)
                        .size(digit_size)
                        .weight(self.style.digit_weight)
                        .color(t.ink)
                        .width(w)
                        .at(ui.painter(), r.center(), Align2::CENTER_CENTER);
                }
            }
            if enabled && ui.is_enabled() && response.clicked() {
                out.action = Some(action);
                out.pointer = response.clicked_by(PointerButton::Primary);
            }
            out.focused |= response.has_focus();
            out.lost_focus |= response.lost_focus();
            out.response = out.response.union(response);
        }
        out
    }
}

fn scale(width: f32) -> f32 {
    (width / FULL).clamp(0., 1.)
}

/// Event flags are for this frame only. Cancellation leaves the value untouched.
pub struct PinResponse {
    pub response: Response,
    pub completed: bool,
    pub cancelled: bool,
}

/// Focusable PIN field. Accepts ASCII digits and paste, preserving leading zeros.
#[must_use]
pub struct PinInput<'a> {
    key: Id,
    value: &'a mut String,
    width: f32,
    style: PinStyle,
    label: &'a str,
    autofocus: bool,
}

impl<'a> PinInput<'a> {
    pub fn new(key: impl Hash + Debug, value: &'a mut String) -> Self {
        Self {
            key: Id::unique(key),
            value,
            width: FULL,
            style: PinStyle::default(),
            label: "PIN",
            autofocus: false,
        }
    }
    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }
    pub fn style(mut self, style: PinStyle) -> Self {
        self.style = style;
        self
    }
    pub fn label(mut self, label: &'a str) -> Self {
        self.label = label;
        self
    }
    /// On first appearance, request focus only if no other control owns it.
    pub fn autofocus(mut self, autofocus: bool) -> Self {
        self.autofocus = autofocus;
        self
    }
    pub fn show(self, ui: &mut Ui) -> PinResponse {
        let w = self.width.min(ui.available_width()).max(0.);
        let area = reserve(ui, Some(w), CELLS_HEIGHT * scale(w));
        self.draw(ui, area, None)
    }

    fn draw(self, ui: &Ui, area: Rect, keypad: Option<(&NumericKeypad<'_>, Rect)>) -> PinResponse {
        let id = ui.make_persistent_id(("bitrix-pin", self.key));
        let busy = keypad.is_some_and(|(pad, _)| pad.busy);
        let enabled = ui.is_enabled() && !busy && area.is_positive();
        let initial = self.autofocus
            && ui
                .ctx()
                .read_response(id)
                .is_none_or(|r| !r.sense.senses_click())
            && ui.memory(|m| m.focused().is_none());
        let mut response = press(ui, id, area, enabled);
        if enabled && (initial || response.clicked()) {
            response.request_focus();
        }
        response.widget_info(|| WidgetInfo::labeled(Role::TextInput, enabled, self.label));
        let mut action = None;
        let mut key_focused = false;
        let mut key_lost_focus = false;
        if let Some((pad, r)) = keypad {
            let keys = pad.draw(ui, r);
            if keys.pointer && enabled {
                response.request_focus();
            }
            key_focused = keys.focused;
            key_lost_focus = keys.lost_focus;
            action = keys.action;
            response = response.union(keys.response);
        }
        let focused = response.has_focus() || key_focused;
        // egui releases focus on Escape before widgets handle the event.
        let cancelled = action == Some(KeypadAction::Cancel)
            || (enabled
                && (focused || response.lost_focus() || key_lost_focus)
                && ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, Key::Escape)));
        let count = self.style.count.clamp(1, MAX_DIGITS);
        let mut inserted = false;
        if enabled && !cancelled {
            let old_len = self.value.len();
            self.value.retain(|c| c.is_ascii_digit());
            self.value.truncate(count);
            let mut changed = self.value.len() != old_len;
            let mut edit = |action| match action {
                KeypadAction::Digit(c) if self.value.len() < count => {
                    self.value.push(c);
                    inserted = true;
                    changed = true;
                }
                KeypadAction::Backspace => changed |= self.value.pop().is_some(),
                _ => {}
            };
            if focused {
                ui.input_mut(|input| {
                    input.events.retain(|event| {
                        match event {
                            Event::Text(s) | Event::Paste(s) => {
                                for c in s.chars().filter(char::is_ascii_digit).take(count) {
                                    edit(KeypadAction::Digit(c));
                                }
                            }
                            Event::Key {
                                key: Key::Backspace,
                                pressed: true,
                                ..
                            } => edit(KeypadAction::Backspace),
                            _ => return true,
                        }
                        false
                    })
                });
            }
            if let Some(action) = action {
                edit(action);
            }
            if changed {
                response.mark_changed();
            }
        }
        let active = enabled && (key_focused || ui.memory(|m| m.has_focus(id)));
        let k = scale(area.width());
        PinStyle {
            count,
            gap: self.style.gap * k,
            radius: (self.style.radius as f32 * k).round() as u8,
            size: self.style.size * k,
            ..self.style
        }
        .paint_with(ui.painter(), Tokens::current(ui), area, self.value, active);
        PinResponse {
            response,
            completed: !cancelled && inserted && self.value.len() == count,
            cancelled,
        }
    }
}
impl Widget for PinInput<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        self.show(ui).response
    }
}

/// Bitrix Shift PIN screen. Use [`Self::show`] to receive completion and cancellation.
#[must_use]
pub struct PinPad<'a> {
    input: PinInput<'a>,
    keypad: NumericKeypad<'a>,
    header: bool,
    error: Option<&'a str>,
    spacing: f32,
}

impl<'a> PinPad<'a> {
    pub fn new(key: impl Hash + Debug, value: &'a mut String) -> Self {
        let id = Id::unique(key);
        Self {
            input: PinInput::new(id, value).autofocus(true),
            keypad: NumericKeypad::new(id),
            header: true,
            error: None,
            spacing: SPACING,
        }
    }
    pub fn width(mut self, width: f32) -> Self {
        self.input.width = width;
        self
    }
    pub fn labels(mut self, labels: PinLabels<'a>) -> Self {
        self.keypad.labels = labels;
        self.input.label = labels.title;
        self
    }
    pub fn input_style(mut self, style: PinStyle) -> Self {
        self.input.style = style;
        self
    }
    pub fn keypad_style(mut self, style: KeypadStyle) -> Self {
        self.keypad.style = style;
        self
    }
    pub fn autofocus(mut self, autofocus: bool) -> Self {
        self.input.autofocus = autofocus;
        self
    }
    pub fn header(mut self, visible: bool) -> Self {
        self.header = visible;
        self
    }
    pub fn spacing(mut self, spacing: f32) -> Self {
        self.spacing = spacing.max(0.);
        self
    }
    pub fn busy(mut self, busy: bool) -> Self {
        self.keypad.busy = busy;
        self
    }
    /// The caller decides when to clear the code after a rejected attempt.
    pub fn error(mut self, error: Option<&'a str>) -> Self {
        self.error = error;
        self
    }

    pub fn show(self, ui: &mut Ui) -> PinResponse {
        let w = self.input.width.min(ui.available_width()).max(0.);
        let k = scale(w);
        let header = if self.header { HEADER_HEIGHT } else { 0. };
        let height = header + CELLS_HEIGHT + self.spacing + self.keypad.style.height();
        let area = reserve(ui, Some(w), height * k);
        if self.header && area.is_positive() {
            let labels = self.keypad.labels;
            let t = Tokens::current(ui);
            let (hint, color) = match (self.keypad.busy, self.error) {
                (true, _) => (labels.busy, t.muted),
                (_, Some(message)) => (message, Theme::current(ui.ctx()).error),
                _ => (labels.hint, t.muted),
            };
            let width = w - 2. * HEADER_INDENT * k;
            text(labels.title)
                .size(TITLE_SIZE * k)
                .weight(TITLE_WEIGHT)
                .color(t.ink)
                .width(width)
                .at(
                    ui.painter(),
                    area.min + vec2(HEADER_INDENT, TITLE_MIDDLE) * k,
                    Align2::LEFT_CENTER,
                );
            text(hint).size(HINT_SIZE * k).color(color).width(width).at(
                ui.painter(),
                area.min + vec2(HEADER_INDENT, HINT_MIDDLE) * k,
                Align2::LEFT_CENTER,
            );
        }
        let cells = Rect::from_min_size(area.min + vec2(0., header * k), vec2(w, CELLS_HEIGHT * k));
        let keys = Rect::from_min_max(cells.left_bottom() + vec2(0., self.spacing * k), area.max);
        let mut out = self.input.draw(ui, cells, Some((&self.keypad, keys)));
        out.response = out.response.with_new_rect(area);
        out
    }
}
impl Widget for PinPad<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        self.show(ui).response
    }
}
