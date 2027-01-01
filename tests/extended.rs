use bitrix_ui::*;
use egui::{
    Color32, Context, Event, FullOutput, Key, Modifiers, PointerButton, RawInput, Rect, Shape, Ui,
    pos2,
};
use std::time::Duration;

fn paint(ctx: &Context, time: f64, events: Vec<Event>, draw: impl FnMut(&mut Ui)) -> FullOutput {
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
    output
}
fn frame(ctx: &Context, time: f64, events: Vec<Event>, draw: impl FnMut(&mut Ui)) -> Duration {
    let output = paint(ctx, time, events, draw);
    output.viewport_output[&egui::ViewportId::ROOT].repaint_delay
}
fn press(x: f32, y: f32, button: PointerButton, pressed: bool) -> Vec<Event> {
    let pos = pos2(x, y);
    vec![
        Event::PointerMoved(pos),
        Event::PointerButton {
            pos,
            pressed,
            button,
            modifiers: Modifiers::NONE,
        },
    ]
}
fn button(x: f32, y: f32, pressed: bool) -> Vec<Event> {
    press(x, y, PointerButton::Primary, pressed)
}
fn moved(x: f32, y: f32) -> Vec<Event> {
    vec![Event::PointerMoved(pos2(x, y))]
}
/// Filled rectangles in painting order.
fn fills(output: &FullOutput) -> Vec<Rect> {
    let rect = |s: &egui::epaint::ClippedShape| match &s.shape {
        Shape::Rect(r) if r.fill != Color32::TRANSPARENT => Some(r.rect),
        _ => None,
    };
    output.shapes.iter().filter_map(rect).collect()
}
/// Horizontal centers of text shapes.
fn letters(output: &FullOutput) -> Vec<f32> {
    let center = |s: &egui::epaint::ClippedShape| match &s.shape {
        Shape::Text(t) => Some(t.visual_bounding_rect().center().x),
        _ => None,
    };
    output.shapes.iter().filter_map(center).collect()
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
        ui.add(RateChart::new("rate", &[f32::NAN, -1.]).line(&[f32::INFINITY]));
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

#[test]
fn knob_waits_at_the_end_instead_of_crossing_the_dead_zone() {
    let ctx = Context::default();
    let mut value = 0.5;
    let mut turn = |time: f64, events: Vec<Event>| {
        frame(&ctx, time, events, |ui| {
            ui.add(Knob::new("volume", &mut value, 0.0..=1.));
        });
        value
    };
    // The dial is 88 points wide, so its center is at 44 × 44.
    turn(0., vec![]);
    turn(0.1, button(74., 69., true));
    assert_eq!(turn(0.2, moved(48., 82.)), 1.);
    assert_eq!(turn(0.3, moved(40., 82.)), 1.);
    assert_eq!(turn(0.4, moved(20., 60.)), 1.);
    assert_eq!(turn(0.5, moved(48., 82.)), 1.);
    assert!(turn(0.6, moved(84., 44.)) < 0.9);
    turn(0.7, button(84., 44., false));
    // A new press still selects any position directly.
    assert!(turn(0.8, button(10., 44., true)) < 0.3);
}

#[test]
fn hold_ignores_the_secondary_button() {
    let ctx = Context::default();
    let mut fired = false;
    let mut draw = |ui: &mut Ui| {
        let hold = HoldButton::new("delete", "Delete", Duration::from_secs(1));
        fired |= ui.add(hold).changed();
    };
    frame(&ctx, 0., vec![], &mut draw);
    let secondary = press(50., 15., PointerButton::Secondary, true);
    frame(&ctx, 0.1, secondary, &mut draw);
    frame(&ctx, 1.3, vec![], &mut draw);
    assert!(!fired);
}

#[test]
fn held_row_follows_the_pointer_above_the_others() {
    let ctx = Context::default();
    let mut items = ["one", "two", "three"];
    let mut draw = |ui: &mut Ui| {
        ui.add(ReorderList::new("order", &mut items));
    };
    paint(&ctx, 0., vec![], &mut draw);
    paint(&ctx, 0.1, button(90., 15., true), &mut draw);
    paint(&ctx, 0.2, moved(90., 65.), &mut draw);
    let rows = fills(&paint(&ctx, 1., moved(90., 65.), &mut draw));
    let tops: Vec<_> = rows.iter().map(|r| r.top()).collect();
    // The second row moved into the first place, the held one is painted last.
    assert_eq!(tops, [0., 96., 50.]);
    let dropped = fills(&paint(&ctx, 1.1, button(90., 65., false), &mut draw));
    let tops: Vec<_> = dropped.iter().map(|r| r.top()).collect();
    assert_eq!(tops, [0., 96., 48.]);
    let settled = fills(&paint(&ctx, 1.2, vec![], &mut draw));
    let tops: Vec<_> = settled.iter().map(|r| r.top()).collect();
    assert_eq!(tops, [0., 48., 96.]);
    assert_eq!(items, ["two", "one", "three"]);
}

#[test]
fn loading_card_needs_one_draw_call() {
    let ctx = Context::default();
    for i in 0..100 {
        let output = paint(&ctx, f64::from(i) * 0.016, vec![], |ui| {
            ui.add(LoadingCard::new());
        });
        assert_eq!(ctx.tessellate(output.shapes, 1.).len(), 1);
    }
}

#[test]
fn counter_units_slide_when_a_digit_disappears() {
    let ctx = Context::default();
    let units = |value: u64, time: f64| {
        let output = paint(&ctx, time, vec![], |ui| {
            ui.add(AnimatedCounter::new("total", value));
        });
        letters(&output).into_iter().fold(0., f32::max)
    };
    units(1000, 0.);
    let start = units(999, 0.1);
    let almost = units(999, 0.349);
    let end = units(999, 0.5);
    assert!(start - end > 20.);
    assert!((almost - end).abs() < 1., "{almost} {end}");
}

#[test]
fn waveform_sticks_keep_the_token_width() {
    let long = [0.5; 300];
    for samples in [&long[..4], &long[..65], &long[..]] {
        let output = paint(&Context::default(), 0., vec![], |ui| {
            ui.add(Waveform::new("wave", samples, &mut 0.));
        });
        let sticks = fills(&output);
        assert_eq!(sticks.len(), 67);
        assert!(sticks.iter().all(|r| (r.width() - 3.).abs() < 0.01));
    }
}

#[test]
fn activity_appears_from_left_to_right_and_blends_levels() {
    let ctx = Context::default();
    let cell = |level: usize, time: f64| {
        let values = [level; 7 * 20];
        let output = paint(&ctx, time, vec![], |ui| {
            ui.add(ActivityGrid::new("year", &values, 7, 20));
        });
        let colors: Vec<_> = output
            .shapes
            .iter()
            .filter_map(|s| match &s.shape {
                Shape::Rect(r) => Some(r.fill),
                _ => None,
            })
            .collect();
        (colors[0], colors[colors.len() - 1])
    };
    cell(4, 0.);
    let (first, last) = cell(4, 0.1);
    assert_eq!((first, last), (TEXT, BG));
    assert_eq!(cell(4, 1.), (TEXT, TEXT));
    cell(0, 1.1);
    let (fading, _) = cell(0, 1.2);
    assert!(fading != TEXT && fading != SURFACE);
    assert_eq!(cell(0, 2.), (SURFACE, SURFACE));
}

#[test]
fn secondary_button_changes_no_values() {
    let ctx = Context::default();
    let (mut seek, mut turn, mut ends) = (0.2, 0.2, [0.2, 0.8]);
    let mut items = ["one", "two", "three"];
    let mut draw = |ui: &mut Ui| {
        ui.spacing_mut().item_spacing.y = 0.;
        ui.add(Waveform::new("wave", &[0.5; 64], &mut seek));
        ui.add(Knob::new("knob", &mut turn, 0.0..=1.));
        ui.add(RangeSlider::new("ends", &mut ends, 0.0..=1.));
        ui.add(ReorderList::new("order", &mut items));
    };
    let mut time = 0.;
    // The waveform is 76 points high, the knob 88, the slider 38, rows start at 202.
    for (x, y) in [(300., 40.), (80., 120.), (200., 180.), (90., 215.)] {
        for (dy, pressed) in [(0., true), (60., true), (60., false)] {
            time += 0.1;
            let events = press(x, y + dy, PointerButton::Secondary, pressed);
            frame(&ctx, time, events, &mut draw);
        }
    }
    assert_eq!((seek, turn, ends), (0.2, 0.2, [0.2, 0.8]));
    assert_eq!(items, ["one", "two", "three"]);
}

#[test]
fn activity_accepts_a_shorter_palette_while_fading() {
    let ctx = Context::default();
    let draw = |time: f64, colors: &[Color32]| {
        paint(&ctx, time, vec![], |ui| {
            ui.add(ActivityGrid::new("year", &[4; 14], 7, 2).colors(colors));
        });
    };
    draw(0., &[]);
    draw(1., &[]);
    draw(1.01, &[SURFACE, TEXT]);
    draw(1.02, &[SURFACE, TEXT]);
}

#[test]
fn rate_chart_grows_from_the_right_on_one_scale() {
    const SLOTS: usize = 20;
    let ctx = Context::default();
    Theme {
        motion: Motion::OFF,
        ..Default::default()
    }
    .install(&ctx);
    let mut area = egui::Rect::NOTHING;
    let mut output = ctx.run_ui(Default::default(), |ui| {
        ui.set_max_width(400.);
        let chart = RateChart::new("rate", &[5., 10.]).line(&[20., 10.]);
        area = ui.add(chart.slots(SLOTS)).rect;
    });
    output.textures_delta.clear();
    let bars: Vec<_> = output
        .shapes
        .iter()
        .filter_map(|shape| match &shape.shape {
            egui::Shape::Rect(bar) if area.contains_rect(bar.rect) => Some(bar.rect),
            _ => None,
        })
        .collect();
    assert_eq!(bars.len(), SLOTS);
    let empty = bars[0].height();
    assert!(bars[..SLOTS - 2].iter().all(|bar| bar.height() == empty));
    let [half, full] = [bars[SLOTS - 2], bars[SLOTS - 1]].map(|bar| bar.height() - empty);
    assert!((full / half - 2.).abs() < 0.01);
    // The line is twice as high as the highest bar, so the bars stop halfway.
    assert!(full < area.height() / 2.);
}

#[test]
fn measured_text_takes_the_same_place_when_drawn() {
    let ctx = Context::default();
    fonts(&ctx);
    let words = || text("Длинная подпись в узком столбце").width(120.0).rows(3);
    let output = paint(&ctx, 0.0, vec![], |ui| {
        let size = words().measure(ui.painter());
        let drawn = words().at(ui.painter(), pos2(10.0, 10.0), egui::Align2::LEFT_TOP);
        assert_eq!(size, drawn.size());
        assert!(size.y > text("Длинная").measure(ui.painter()).y);
    });
    // Measuring draws nothing by itself.
    assert_eq!(letters(&output).len(), 1);
}
