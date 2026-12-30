//! Keyboard and pointer helpers shared by all components.
use egui::{Id, Key, Pos2, Response, Role, Ui, WidgetInfo};

/// Handle activation before painting so only one option appears selected.
pub(crate) fn selection(ui: &Ui, cells: &[Response]) -> Option<usize> {
    for (i, cell) in cells.iter().enumerate() {
        if cell.clicked() {
            cell.request_focus();
            return Some(i);
        }
        if !cell.has_focus() {
            continue;
        }
        capture_arrows(ui, cell.id);
        let next = ui.input_mut(|input| {
            let mut pressed = |key| input.consume_key(egui::Modifiers::NONE, key);
            let n = cells.len();
            if pressed(Key::ArrowLeft) {
                Some((i + n - 1) % n)
            } else if pressed(Key::ArrowRight) {
                Some((i + 1) % n)
            } else if pressed(Key::Home) {
                Some(0)
            } else if pressed(Key::End) {
                Some(n - 1)
            } else {
                None
            }
        });
        if let Some(index) = next {
            cells[index].request_focus();
            return Some(index);
        }
    }
    None
}

/// Where the primary button holds the widget. Other buttons must not change values.
pub(crate) fn pointer(ui: &Ui, r: &Response) -> Option<Pos2> {
    let primary = ui.input(|i| i.pointer.primary_down() || i.pointer.primary_released());
    r.interact_pointer_pos().filter(|_| primary)
}

/// What a screen reader announces for a read-only share of a whole.
pub(crate) fn reading(ui: &Ui, role: Role, part: f32) -> WidgetInfo {
    WidgetInfo {
        value: Some(f64::from(part)),
        ..WidgetInfo::labeled(role, ui.is_enabled(), format!("{:.0}%", part * 100.))
    }
}

pub(crate) fn capture_arrows(ui: &Ui, id: Id) {
    ui.memory_mut(|m| {
        m.set_focus_lock_filter(
            id,
            egui::EventFilter {
                horizontal_arrows: true,
                ..Default::default()
            },
        )
    });
}
