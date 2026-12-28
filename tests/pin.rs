mod common;
use bitrix_ui::*;
use common::{click, frame, key};
use egui::{Context, Event, Key, Rect, Shape, vec2};

fn pad(ctx: &Context, value: &mut String, events: Vec<Event>, busy: bool) -> PinResponse {
    let mut result = None;
    frame(ctx, events, |ui| {
        result = Some(PinPad::new("pair", value).busy(busy).show(ui));
    });
    result.unwrap()
}

#[test]
fn shift_layout_has_six_cells_and_ten_raised_digit_keys() {
    let ctx = Context::default();
    fonts(&ctx);
    let mut area = Rect::NOTHING;
    let out = frame(&ctx, vec![], |ui| {
        area = ui.add(PinPad::new("pair", &mut String::new())).rect;
    });
    assert_eq!(area.size(), vec2(392., 617.));
    let rects: Vec<_> = out
        .shapes
        .iter()
        .filter_map(|s| match &s.shape {
            Shape::Rect(r) => Some(r),
            _ => None,
        })
        .collect();
    let digit_keys: Vec<_> = rects.iter().filter(|r| r.fill == SURFACE).collect();
    assert_eq!(digit_keys.len(), 10);
    for (i, key) in digit_keys.iter().enumerate() {
        let index = if i == 9 { 10 } else { i };
        assert_eq!(key.corner_radius.nw, 24);
        assert_eq!(key.rect.height(), 86.);
        let expected = vec2(
            (index % 3) as f32 * (368. / 3. + 12.),
            237. + (index / 3) as f32 * 98.,
        );
        assert!((key.rect.min - area.min - expected).length() < 0.01);
    }
    let cells: Vec<_> = rects.iter().filter(|r| r.stroke.width == 1.5).collect();
    assert_eq!(cells.len(), 6);
    assert_eq!(cells[0].rect.min - area.min, vec2(0., 99.));
    assert_eq!(cells[0].rect.height(), 58.);
    assert_eq!(cells[0].stroke.color, TEXT);
    assert!(cells[1..].iter().all(|r| r.stroke.color == RAISED));
}

#[test]
fn keyboard_paste_and_touch_fill_once_then_backspace_and_cancel() {
    let ctx = Context::default();
    let mut value = String::new();
    let area = pad(&ctx, &mut value, vec![], false).response.rect;
    let tap = |x, y| click(area.left() + x, area.top() + y);
    assert!(
        pad(&ctx, &mut value, tap(195., 580.), false)
            .response
            .changed()
    );
    assert_eq!(value, "0");
    let typed = vec![Event::Text("a2".into()), Event::Paste("3 4-5x6 78".into())];
    let out = pad(&ctx, &mut value, typed, false);
    assert_eq!(value, "023456");
    assert!(out.completed && out.response.changed());
    let extra = pad(&ctx, &mut value, tap(60., 280.), false);
    assert!(!extra.completed && !extra.response.changed());
    pad(&ctx, &mut value, tap(330., 580.), false);
    pad(&ctx, &mut value, key(Key::Backspace), false);
    assert_eq!(value, "0234");
    let cancel = pad(&ctx, &mut value, tap(60., 580.), false);
    assert!(cancel.cancelled && !cancel.response.changed());
    assert_eq!(value, "0234");
    assert!(pad(&ctx, &mut value, key(Key::Escape), false).cancelled);
}

#[test]
fn busy_blocks_edits_and_still_allows_cancel() {
    let ctx = Context::default();
    let mut value = "002".to_string();
    let pos = pad(&ctx, &mut value, vec![], true).response.rect.min;
    for events in [
        click(pos.x + 65., pos.y + 280.),
        click(pos.x + 330., pos.y + 580.),
        key(Key::Backspace),
        vec![Event::Paste("123".into())],
    ] {
        let r = pad(&ctx, &mut value, events, true);
        assert!(!r.response.changed() && !r.completed);
    }
    assert!(pad(&ctx, &mut value, click(pos.x + 65., pos.y + 580.), true).cancelled);
    assert_eq!(value, "002");
}

#[test]
fn two_fields_do_not_share_digits_or_focus() {
    let ctx = Context::default();
    let mut first = String::new();
    let mut second = String::new();
    let mut row = Rect::NOTHING;
    for i in 0..4 {
        let events = match i {
            1 => vec![Event::Text("12".into())],
            2 => click(row.center().x, row.center().y),
            3 => vec![Event::Paste("0x78".into())],
            _ => vec![],
        };
        frame(&ctx, events, |ui| {
            ui.add(PinInput::new("one", &mut first).autofocus(true));
            row = ui
                .add(PinInput::new("two", &mut second).autofocus(true))
                .rect;
        });
    }
    assert_eq!((first.as_str(), second.as_str()), ("12", "078"));
}

#[test]
fn masked_field_has_only_mask_glyphs_and_honors_the_count() {
    let ctx = Context::default();
    fonts(&ctx);
    let mut pin = String::new();
    let out = frame(&ctx, vec![Event::Paste("123456".into())], |ui| {
        let style = PinStyle {
            count: 4,
            mask: Some('•'),
            ..Default::default()
        };
        let result = PinInput::new("one", &mut pin)
            .style(style)
            .autofocus(true)
            .show(ui);
        assert!(result.completed);
    });
    let painted: Vec<_> = out
        .shapes
        .iter()
        .filter_map(|s| match &s.shape {
            Shape::Text(t) => Some(t.galley.text()),
            _ => None,
        })
        .collect();
    assert_eq!(painted, ["•"; 4]);
    assert_eq!(pin, "1234");
}

#[test]
fn keypad_maps_all_keys_without_relying_on_localized_labels() {
    use KeypadAction::*;
    let ctx = Context::default();
    let mut area = Rect::NOTHING;
    let mut draw = |events| {
        let mut action = None;
        frame(&ctx, events, |ui| {
            let keys = NumericKeypad::new("keys")
                .labels(PinLabels {
                    cancel: "0",
                    backspace: "Remove",
                    ..Default::default()
                })
                .show(ui);
            area = keys.response.rect;
            action = keys.action;
        });
        (area, action)
    };
    let (keys, _) = draw(vec![]);
    let actions = [
        Digit('1'),
        Digit('2'),
        Digit('3'),
        Digit('4'),
        Digit('5'),
        Digit('6'),
        Digit('7'),
        Digit('8'),
        Digit('9'),
        Cancel,
        Digit('0'),
        Backspace,
    ];
    for (i, action) in actions.into_iter().enumerate() {
        let p = keys.min + vec2(61. + (i % 3) as f32 * 135., 43. + (i / 3) as f32 * 98.);
        assert_eq!(draw(click(p.x, p.y)).1, Some(action));
    }
}

#[test]
fn headerless_widget_scales_down_in_a_narrow_layout() {
    let ctx = Context::default();
    let mut pin = "12".to_string();
    frame(&ctx, vec![], |ui| {
        let r = ui.add_enabled(
            false,
            PinPad::new("small", &mut pin).header(false).width(196.),
        );
        assert_eq!(r.rect.size(), vec2(196., 259.));
        assert!(!r.changed());
    });
}
