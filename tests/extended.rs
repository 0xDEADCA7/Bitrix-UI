use bitrix_ui::*;
use egui::{Context, Event, Key, Modifiers, PointerButton, RawInput, Ui, pos2};
use std::time::Duration;

fn frame(ctx: &Context, time: f64, events: Vec<Event>, draw: impl FnMut(&mut Ui)) -> Duration {
    let mut output = ctx.run_ui(
        RawInput {
            screen_rect: Some(rect(0., 0., 400., 1200.)),
            time: Some(time),
            events,
            ..Default::default()
        },
        draw,
    );
    output.textures_delta.clear();
    output.viewport_output[&egui::ViewportId::ROOT].repaint_delay
}
fn button(x: f32, y: f32, pressed: bool) -> Vec<Event> {
    let pos = pos2(x, y);
    vec![
        Event::PointerMoved(pos),
        Event::PointerButton {
            pos,
            pressed,
            button: PointerButton::Primary,
            modifiers: Modifiers::NONE,
        },
    ]
}
fn arrow(key: Key) -> Vec<Event> {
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

#[test]
fn waveform_drag_and_keyboard_seek() {
    let ctx = Context::default();
    let mut value = 0.;
    let mut draw = |ui: &mut Ui| {
        ui.add(Waveform::new("wave", &[0., -0.8, 1.], &mut value));
    };
    frame(&ctx, 0., vec![], &mut draw);
    frame(&ctx, 0.1, button(100., 20., true), &mut draw);
    frame(
        &ctx,
        0.2,
        vec![Event::PointerMoved(pos2(300., 20.))],
        &mut draw,
    );
    frame(&ctx, 0.3, button(300., 20., false), &mut draw);
    assert_eq!(value, 0.75);
    frame(&ctx, 0.4, arrow(Key::Home), |ui| {
        ui.add(Waveform::new("wave", &[], &mut value));
    });
    assert_eq!(value, 0.);
}

#[test]
fn hold_is_cancelled_on_leave_and_fires_once() {
    let ctx = Context::default();
    let mut count = 0;
    let mut draw = |ui: &mut Ui| {
        if ui
            .add(HoldButton::new("confirm", "Hold", Duration::from_secs(1)))
            .changed()
        {
            count += 1;
        }
    };
    frame(&ctx, 0., vec![], &mut draw);
    frame(&ctx, 0.1, button(50., 15., true), &mut draw);
    frame(&ctx, 0.2, button(50., 15., false), &mut draw);
    frame(&ctx, 0.3, button(50., 15., true), &mut draw);
    frame(
        &ctx,
        0.4,
        vec![Event::PointerMoved(pos2(50., 90.))],
        &mut draw,
    );
    frame(
        &ctx,
        1.4,
        vec![Event::PointerMoved(pos2(50., 15.))],
        &mut draw,
    );
    frame(&ctx, 1.5, button(50., 15., false), &mut draw);
    frame(&ctx, 1.6, button(50., 15., true), &mut draw);
    frame(&ctx, 2.7, vec![], &mut draw);
    frame(&ctx, 2.8, vec![], &mut draw);
    assert_eq!(count, 1);
}
#[test]
fn range_handles_cannot_cross() {
    let ctx = Context::default();
    let mut values = [0.25, 0.75];
    let mut draw = |ui: &mut Ui| {
        ui.add(RangeSlider::new("range", &mut values, 0.0..=1.));
    };
    frame(&ctx, 0., vec![], &mut draw);
    frame(&ctx, 0.1, button(100., 15., true), &mut draw);
    frame(
        &ctx,
        0.2,
        vec![Event::PointerMoved(pos2(395., 15.))],
        &mut draw,
    );
    frame(&ctx, 0.3, button(395., 15., false), &mut draw);
    assert_eq!(values, [0.75, 0.75]);
}
#[test]
fn rows_move_on_drop_and_keep_keyboard_focus() {
    let ctx = Context::default();
    let mut items = ["one", "two", "three"];
    let mut draw = |ui: &mut Ui| {
        ui.add(ReorderList::new("order", &mut items));
    };
    frame(&ctx, 0., vec![], &mut draw);
    frame(&ctx, 0.1, button(90., 15., true), &mut draw);
    frame(
        &ctx,
        0.2,
        vec![Event::PointerMoved(pos2(90., 110.))],
        &mut draw,
    );
    frame(&ctx, 0.3, button(90., 110., false), &mut draw);
    assert_eq!(items, ["two", "three", "one"]);
    frame(&ctx, 0.4, vec![], |ui| {
        ui.add(ReorderList::new("order", &mut items));
    });
    frame(&ctx, 0.5, arrow(Key::ArrowUp), |ui| {
        ui.add(ReorderList::new("order", &mut items));
    });
    assert_eq!(items, ["two", "one", "three"]);
}

#[test]
fn toast_timers_are_independent_with_motion_off() {
    let ctx = Context::default();
    Theme {
        motion: Motion::OFF,
        ..Default::default()
    }
    .install(&ctx);
    let mut stack = ToastStack::new();
    stack.push("one", Duration::from_secs(1));
    stack.push("two", Duration::from_secs(2));
    frame(&ctx, 0., vec![], |ui| stack.show(ui));
    frame(&ctx, 1., vec![], |ui| stack.show(ui));
    assert_eq!(stack.len(), 1);
    frame(&ctx, 2., vec![], |ui| stack.show(ui));
    assert!(stack.is_empty());
}

#[test]
fn frozen_gallery_is_idle_and_disabled_input_does_not_mutate() {
    let ctx = Context::default();
    Theme {
        motion: Motion::OFF,
        ..Default::default()
    }
    .install(&ctx);
    let mut value = 0.25;
    let mut draw = |ui: &mut Ui| {
        ui.disable();
        ui.add(Knob::new("volume", &mut value, 0.0..=1.));
        ui.add(Waveform::new("wave", &[], &mut value));
        ui.add(Spectrum::new("spec", &[f32::NAN, -1.]));
        ui.add(LevelMeter::new("peak", 0.5));
        ui.add(AnimatedCounter::new("number", u64::MAX));
        ui.add(ActivityGrid::new("activity", &[], 0, 0));
        ui.add(Sparkline::new("spark", &[f32::NAN]));
        ui.add(RingProgress::new("ring", 1.3));
        ui.add(RangeSlider::new("range", &mut [0., 1.], 0.0..=1.));
        ui.add(HoldButton::new("hold", "Hold", Duration::ZERO));
        ui.add(ReorderList::new("rows", &mut ["one", "two"]));
        ui.add(LoadingCard::new());
        ui.add(Stepper::new("steps", &["a", "b"], 1));
    };
    frame(&ctx, 0., vec![], &mut draw);
    frame(&ctx, 0.1, button(35., 12., true), &mut draw);
    frame(&ctx, 0.2, button(35., 12., false), &mut draw);
    for i in 1..5 {
        frame(&ctx, i as f64, vec![], &mut draw);
    }
    assert_eq!(frame(&ctx, 6., vec![], &mut draw), Duration::MAX);
    assert_eq!(value, 0.25);
}
