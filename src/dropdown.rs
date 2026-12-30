use crate::{Effects, Icon, Theme, hit, icon, plate, text};
use egui::{Align2, Frame, Key, Popup, Rect, Sense, Stroke, Ui, vec2};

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
        let theme = Theme::current(ui.ctx());
        let button = hit(ui, ("dropdown", key), r, label, true);
        ui.ctx().accesskit_node_builder(button.id, |node| {
            node.set_role(egui::accesskit::Role::ComboBox);
            node.set_value(*current);
        });
        let popup = Popup::from_toggle_button_response(&button);
        let open = popup.is_open();
        let mut next = *selected;
        plate(ui, &button, self.radius, self.fill.unwrap_or(theme.surface));
        text(current)
            .size(self.size)
            .color(theme.text)
            .weight(500.0)
            .width((r.width() - 54.0).max(0.0))
            .at(
                ui.painter(),
                r.left_center() + vec2(16.0, 0.0),
                Align2::LEFT_CENTER,
            );
        let c = r.right_center() - vec2(20.0, 0.0);
        let dy = if animate {
            2.5 - 5.0
                * Effects::current(ui.ctx()).toggle.toggle(
                    ui.ctx(),
                    button.id.with("chevron"),
                    open,
                    theme.motion.toggle,
                )
        } else if open {
            -2.5
        } else {
            2.5
        };
        ui.painter().line(
            vec![c + vec2(-5.0, -dy), c + vec2(0.0, dy), c + vec2(5.0, -dy)],
            Stroke::new(1.7, theme.text),
        );
        let frame = Frame::NONE
            .inner_margin(5)
            .corner_radius(self.popup_radius)
            .fill(self.popup_fill.unwrap_or(theme.raised));
        popup
            .frame(frame)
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
                let row_height = self.row_height.max(1.0);
                let rows = self.max_rows.clamp(1, options.len());
                let max_height =
                    (row_height * rows as f32).min(menu.ctx().content_rect().height() * 0.7);
                egui::ScrollArea::vertical()
                    .id_salt(button.id)
                    .max_height(max_height)
                    .auto_shrink([false, true])
                    .show(menu, |menu| {
                        for (i, &name) in options.iter().enumerate() {
                            let (area, _) = menu.allocate_exact_size(
                                vec2(
                                    menu.available_width().min((r.width() - 10.0).max(0.0)),
                                    row_height,
                                ),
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
                            if i == index || item.has_focus() {
                                menu.painter()
                                    .rect_filled(area, self.item_radius, theme.surface);
                            }
                            text(name)
                                .size(self.size)
                                .weight(500.0)
                                .width((area.width() - 44.0).max(0.0))
                                .at(
                                    menu.painter(),
                                    area.left_center() + vec2(11.0, 0.0),
                                    Align2::LEFT_CENTER,
                                );
                            if i == *selected {
                                icon(
                                    menu.painter(),
                                    Icon::Check,
                                    area.right_center() - vec2(15.0, 0.0),
                                    16.0,
                                    theme.text,
                                );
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
}
