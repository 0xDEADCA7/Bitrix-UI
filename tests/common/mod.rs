use bitrix_ui::rect;
use egui::{Context, Event, Key, Modifiers, PointerButton, RawInput, Ui, pos2};
pub fn frame(ctx: &Context, events: Vec<Event>, draw: impl FnMut(&mut Ui)) -> egui::FullOutput {
    let mut result = ctx.run_ui(
        RawInput {
            events,
            screen_rect: Some(rect(0., 0., 440., 692.)),
            ..Default::default()
        },
        draw,
    );
    result.textures_delta.clear();
    result
}
pub fn click(x: f32, y: f32) -> Vec<Event> {
    let pos = pos2(x, y);
    let button = |pressed| Event::PointerButton {
        pos,
        button: PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    };
    vec![Event::PointerMoved(pos), button(true), button(false)]
}
pub fn key(key: Key) -> Vec<Event> {
    [true, false]
        .into_iter()
        .map(|pressed| Event::Key {
            key,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers: Modifiers::NONE,
        })
        .collect()
}
