use crate::paint::{chevron, plate};
use crate::{Effects, Icon, Theme, Tokens, hit, icon, text};
use egui::accesskit::Action;
use egui::{Align2, Frame, Key, Popup, Rect, Sense, Stroke, Ui, vec2};

/// Space between the edge of the popup and its rows.
pub(crate) const POPUP_PADDING: i8 = 5;
/// Space between the edges of the button and its words and arrow.
const TEXT_INDENT: f32 = 16.0;
const ARROW_INDENT: f32 = 20.0;
const ARROW_ROOM: f32 = 54.0;
/// Half of the width and of the height of the arrow.
const ARROW: [f32; 2] = [5.0, 2.5];
const ARROW_STROKE: f32 = 1.7;
const ROW_INDENT: f32 = 11.0;
const CHECK_INDENT: f32 = 15.0;
const CHECK_SIZE: f32 = 16.0;
/// Room of the check mark in a row.
const CHECK_ROOM: f32 = 22.0;
const WEIGHT: f32 = 500.0;
/// The largest part of the window height that a popup takes.
const POPUP_SHARE: f32 = 0.7;

/// A compact single-select menu. Use a stable key and unique option labels.
/// Returns true when the selected index changes. The caller owns the selection.
pub fn dropdown(
    ui: &Ui,
    key: impl std::hash::Hash + std::fmt::Debug,
    r: Rect,
    label: &str,
    options: &[&str],
    selected: &mut usize,
) -> bool {
    DropdownStyle::default().show(ui, key, r, label, options, selected)
}

#[derive(Clone, Copy, Debug)]
pub struct DropdownStyle {
    pub radius: u8,
    pub popup_radius: u8,
    pub item_radius: u8,
    pub row_height: f32,
    pub max_rows: usize,
    pub size: f32,
    pub gap: f32,
    pub fill: Option<egui::Color32>,
    pub popup_fill: Option<egui::Color32>,
}
impl Default for DropdownStyle {
    fn default() -> Self {
        Self {
            radius: 15,
            popup_radius: 17,
            item_radius: 12,
            row_height: 37.0,
            max_rows: 8,
            size: 15.0,
            gap: 4.0,
            fill: None,
            popup_fill: None,
        }
    }
}
impl DropdownStyle {
    /// Scroll long lists while keeping the keyboard cursor visible.
    pub fn show(
        self,
        ui: &Ui,
        key: impl std::hash::Hash + std::fmt::Debug,
        r: Rect,
        label: &str,
        options: &[&str],
        selected: &mut usize,
    ) -> bool {
        self.show_with_chevron(ui, key, r, label, options, selected, false)
    }

    /// Opt in to animating the chevron with the theme's toggle timing.
    // Grouping these arguments would break existing public callers of show_with_chevron.
    #[allow(clippy::too_many_arguments)]
    pub fn show_with_chevron(
        self,
        ui: &Ui,
        key: impl std::hash::Hash + std::fmt::Debug,
        r: Rect,
        label: &str,
        options: &[&str],
        selected: &mut usize,
        animate: bool,
    ) -> bool {
        if !r.is_positive() {
            return false;
        }
        let Some(current) = options.get(*selected) else {
            return false;
        };
        let t = Tokens::current(ui);
        let button = hit(ui, ("dropdown", key), r, label, true);
        let popup = Popup::from_toggle_button_response(&button);
        // A popup lives on a separate layer and does not inherit the owner's disabled state.
        if !button.enabled() {
            Popup::close_id(ui.ctx(), popup.get_id());
        }
        let mut open = popup.is_open();
        // A screen reader does not press a combo box, it asks to expand or to collapse it.
        let action = if open {
            Action::Collapse
        } else {
            Action::Expand
        };
        if button.enabled() && ui.input(|i| i.has_accesskit_action_request(button.id, action)) {
            Popup::toggle_id(ui.ctx(), popup.get_id());
            open = !open;
        }
        ui.ctx().accesskit_node_builder(button.id, |node| {
            node.set_role(egui::accesskit::Role::ComboBox);
            node.set_value(*current);
            node.set_expanded(open);
            if button.enabled() {
                node.add_action(if open {
                    Action::Collapse
                } else {
                    Action::Expand
                });
            }
        });
        let mut next = *selected;
        plate(ui, &button, self.radius, self.fill.unwrap_or(t.surface));
        text(current)
            .size(self.size)
            .color(t.ink)
            .weight(WEIGHT)
            .width((r.width() - ARROW_ROOM).max(0.0))
            .at(
                ui.painter(),
                r.left_center() + vec2(TEXT_INDENT, 0.0),
                Align2::LEFT_CENTER,
            );
        let [half, height] = ARROW;
        let dy = if animate {
            height
                - 2.0
                    * height
                    * Effects::current(ui.ctx()).toggle.toggle(
                        ui.ctx(),
                        button.id.with("chevron"),
                        open,
                        Theme::current(ui.ctx()).motion.toggle,
                    )
        } else if open {
            -height
        } else {
            height
        };
        chevron(
            ui.painter(),
            r.right_center() - vec2(ARROW_INDENT, 0.0),
            vec2(0.0, dy),
            vec2(half, 0.0),
            Stroke::new(ARROW_STROKE, t.ink),
        );
        if !button.enabled() {
            return false;
        }
        popup
            .frame(self.popup_frame(t))
            .width(r.width())
            .gap(self.gap)
            .show(|menu| {
                menu.spacing_mut().item_spacing = vec2(0.0, 0.0);
                let cursor = button.id.with("cursor");
                let mut index = if button.clicked() {
                    *selected
                } else {
                    menu.ctx()
                        .data(|d| d.get_temp::<usize>(cursor))
                        .unwrap_or(*selected)
                        .min(options.len() - 1)
                };
                let (up, down, accept) = menu.input_mut(|i| {
                    (
                        i.consume_key(egui::Modifiers::NONE, Key::ArrowUp),
                        i.consume_key(egui::Modifiers::NONE, Key::ArrowDown),
                        i.consume_key(egui::Modifiers::NONE, Key::Enter),
                    )
                });
                if up {
                    index = (index + options.len() - 1) % options.len();
                }
                if down {
                    index = (index + 1) % options.len();
                }
                let inner = (r.width() - 2.0 * f32::from(POPUP_PADDING)).max(0.0);
                let row_height = self.row_height.max(1.0);
                let rows = self.max_rows.clamp(1, options.len());
                let max_height = (row_height * rows as f32)
                    .min(menu.ctx().content_rect().height() * POPUP_SHARE);
                egui::ScrollArea::vertical()
                    .id_salt(button.id)
                    .max_height(max_height)
                    .auto_shrink([false, true])
                    .show(menu, |menu| {
                        for (i, &name) in options.iter().enumerate() {
                            let (area, _) = menu.allocate_exact_size(
                                vec2(menu.available_width().min(inner), row_height),
                                Sense::hover(),
                            );
                            let item = hit(menu, (button.id, i), area, name, true);
                            if (i == index && (up || down || button.clicked()))
                                || item.gained_focus()
                            {
                                menu.scroll_to_rect(area, None);
                            }
                            if item.hovered()
                                && menu.input(|i| i.pointer.delta() != egui::Vec2::ZERO)
                            {
                                index = i;
                            }
                            let is_lit = i == index || item.has_focus();
                            self.paint_row(menu, t, area, name, is_lit, CHECK_ROOM);
                            if i == *selected {
                                let place = area.right_center() - vec2(CHECK_INDENT, 0.0);
                                icon(menu.painter(), Icon::Check, place, CHECK_SIZE, t.ink);
                            }
                            if item.clicked() || (accept && i == index && !button.clicked()) {
                                next = i;
                                menu.close();
                                button.request_focus();
                            }
                        }
                    });
                menu.ctx().data_mut(|d| d.insert_temp(cursor, index));
            });
        let changed = next != *selected;
        *selected = next;
        changed
    }

    /// The popup shared by lists and menus.
    pub(crate) fn popup_frame(self, t: Tokens) -> Frame {
        Frame::NONE
            .inner_margin(POPUP_PADDING)
            .corner_radius(self.popup_radius)
            .fill(self.popup_fill.unwrap_or(t.border))
    }

    /// `reserved` is the room at the right that the words must not enter.
    pub(crate) fn paint_row(
        self,
        ui: &Ui,
        t: Tokens,
        area: Rect,
        name: &str,
        is_lit: bool,
        reserved: f32,
    ) {
        if is_lit {
            ui.painter().rect_filled(area, self.item_radius, t.surface);
        }
        text(name)
            .size(self.size)
            .weight(WEIGHT)
            .color(t.ink)
            .width((area.width() - 2.0 * ROW_INDENT - reserved).max(0.0))
            .at(
                ui.painter(),
                area.left_center() + vec2(ROW_INDENT, 0.0),
                Align2::LEFT_CENTER,
            );
    }
}
