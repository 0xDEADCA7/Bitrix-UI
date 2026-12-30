use crate::{DropdownStyle, Theme, hit, text};
use egui::{Align2, Frame, Key, Modifiers, Popup, Response, Sense, Ui, vec2};

/// Actions of one record. Opens at the pointer on a secondary click or Shift+F10.
///
/// Pass only the actions that are possible now. The result is an index into that list.
#[derive(Clone, Copy)]
#[must_use]
pub struct Menu<'a> {
    items: &'a [&'a str],
    width: f32,
    on_click: bool,
    style: DropdownStyle,
}
impl<'a> Menu<'a> {
    pub fn new(items: &'a [&'a str]) -> Self {
        Self {
            items,
            width: 220.0,
            on_click: false,
            style: DropdownStyle::default(),
        }
    }
    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }
    /// Open below the widget on an ordinary click. For a button that has no other action.
    pub fn on_click(mut self) -> Self {
        self.on_click = true;
        self
    }
    pub fn style(mut self, style: DropdownStyle) -> Self {
        self.style = style;
        self
    }

    pub fn show(self, ui: &Ui, owner: &Response) -> Option<usize> {
        const PADDING: i8 = 5;
        const TEXT_INDENT: f32 = 11.0;
        let shortcut = owner.has_focus()
            && ui.input_mut(|input| input.consume_key(Modifiers::SHIFT, Key::F10));
        let id = Popup::default_response_id(owner);
        if shortcut {
            Popup::open_id(ui.ctx(), id);
        }
        // Without a pointer position the menu was opened from the keyboard.
        let at_pointer = owner.secondary_clicked() || Popup::position_of_id(ui.ctx(), id).is_some();
        let popup = match (self.on_click, at_pointer) {
            (true, _) => Popup::menu(owner),
            (false, true) => Popup::context_menu(owner),
            (false, false) => Popup::context_menu(owner).anchor(owner.rect),
        };
        let theme = Theme::current(ui.ctx());
        let frame = Frame::NONE
            .inner_margin(PADDING)
            .corner_radius(self.style.popup_radius)
            .fill(self.style.popup_fill.unwrap_or(theme.raised));
        let mut chosen = None;
        popup
            .frame(frame)
            .width(self.width)
            .gap(self.style.gap)
            .show(|menu| {
                menu.spacing_mut().item_spacing = vec2(0.0, 0.0);
                let size = vec2(
                    self.width - 2.0 * f32::from(PADDING),
                    self.style.row_height.max(1.0),
                );
                for (index, name) in self.items.iter().enumerate() {
                    let (area, _) = menu.allocate_exact_size(size, Sense::hover());
                    let item = hit(menu, (owner.id, index), area, name, true);
                    // egui itself moves the focus between rows with the arrows.
                    let fill = if item.hovered() || item.has_focus() {
                        theme.surface
                    } else {
                        theme.raised
                    };
                    menu.painter()
                        .rect_filled(area, self.style.item_radius, fill);
                    text(name)
                        .size(self.style.size)
                        .weight(500.0)
                        .width((size.x - 2.0 * TEXT_INDENT).max(0.0))
                        .at(
                            menu.painter(),
                            area.left_center() + vec2(TEXT_INDENT, 0.0),
                            Align2::LEFT_CENTER,
                        );
                    if item.clicked() {
                        chosen = Some(index);
                        menu.close();
                        // The keyboard continues from the widget, the mouse needs no ring there.
                        if item.has_focus() {
                            owner.request_focus();
                        }
                    }
                }
            });
        chosen
    }
}
