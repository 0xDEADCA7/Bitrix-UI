//! State transitions across frames and multiple input events in one frame.
mod common;

use bitrix_ui::*;
use common::{click, frame, key};
use egui::{Context, Event, Key, Modifiers, PointerButton, RawInput, Ui, pos2};
use std::time::Duration;

fn still() -> Context {
    let ctx = Context::default();
    Theme {
        motion: Motion::OFF,
        ..Default::default()
    }
    .install(&ctx);
    ctx
}

fn timed(ctx: &Context, time: f64, events: Vec<Event>, ui: impl FnMut(&mut Ui)) {
    let mut output = ctx.run_ui(
        RawInput {
            time: Some(time),
            events,
            screen_rect: Some(rect(0., 0., 440., 692.)),
            ..Default::default()
        },
        ui,
    );
    output.textures_delta.clear();
}

fn mouse(y: f32, pressed: bool) -> Vec<Event> {
    let pos = pos2(60., y);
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

fn hold_fired(ctx: &Context, time: f64, events: Vec<Event>) -> bool {
    let mut fired = false;
    timed(ctx, time, events, |ui| {
        fired |= ui
            .add(HoldButton::new("remove", "Delete", Duration::from_secs(1)))
            .changed();
    });
    fired
}

#[test]
fn a_new_space_press_restarts_confirmation() {
    let ctx = still();
    let space = key(Key::Space);
    assert!(!hold_fired(&ctx, 0., vec![]));
    assert!(!hold_fired(&ctx, 0.1, key(Key::Tab)));
    assert!(!hold_fired(&ctx, 0.2, vec![space[0].clone()]));
    // Release and press arrive together in the next input batch.
    assert!(!hold_fired(
        &ctx,
        0.95,
        vec![space[1].clone(), space[0].clone()]
    ));
    assert!(
        !hold_fired(&ctx, 1.25, vec![]),
        "only 300 ms since the second press"
    );
    assert!(hold_fired(&ctx, 2., vec![]));
    assert!(!hold_fired(&ctx, 2.1, vec![]));
}

#[test]
fn keyboard_repeat_does_not_restart_the_confirmation_timer() {
    let ctx = still();
    let enter = key(Key::Enter);
    assert!(!hold_fired(&ctx, 0., vec![]));
    assert!(!hold_fired(&ctx, 0.1, key(Key::Tab)));
    assert!(!hold_fired(&ctx, 0.2, vec![enter[0].clone()]));
    // egui flags a second key-down without a release as a repeat.
    assert!(!hold_fired(&ctx, 0.95, vec![enter[0].clone()]));
    assert!(hold_fired(&ctx, 1.25, vec![]));
    assert!(!hold_fired(&ctx, 2., vec![enter[0].clone()]));
}

#[test]
fn leaving_and_returning_within_one_frame_cancels_confirmation() {
    let ctx = still();
    assert!(!hold_fired(&ctx, 0., vec![]));
    assert!(!hold_fired(&ctx, 0.1, mouse(15., true)));
    let movement = vec![
        Event::PointerMoved(pos2(60., 120.)),
        Event::PointerMoved(pos2(60., 15.)),
    ];
    assert!(!hold_fired(&ctx, 0.75, movement));
    assert!(!hold_fired(&ctx, 1.2, vec![]));
    assert!(!hold_fired(&ctx, 2., vec![]));
    assert!(!hold_fired(&ctx, 2.1, mouse(15., false)));
    assert!(!hold_fired(&ctx, 2.2, mouse(15., true)));
    assert!(hold_fired(&ctx, 3.3, vec![]));
}

#[test]
fn secondary_press_does_not_transfer_keyboard_focus_to_a_dial() {
    let ctx = still();
    let mut value = 0.5;
    let mut press = mouse(20., true);
    let mut release = mouse(20., false);
    for event in press.iter_mut().chain(&mut release) {
        if let Event::PointerButton { button, .. } = event {
            *button = PointerButton::Secondary;
        }
    }
    for events in [vec![], press, release, key(Key::ArrowRight)] {
        frame(&ctx, events, |ui| {
            ui.add(Knob::new("volume", &mut value, 0.0..=1.));
        });
    }
    assert_eq!(value, 0.5);
}

fn refresh_during_drag(refresh: impl FnOnce(&mut Vec<&str>)) {
    let ctx = Context::default();
    let mut items = vec!["A", "B", "C", "D"];
    let show = |events, items: &mut Vec<&str>| {
        frame(&ctx, events, |ui| {
            ui.add(ReorderList::new("order", items));
        });
    };
    show(vec![], &mut items);
    show(mouse(65., true), &mut items); // grab B
    show(vec![Event::PointerMoved(pos2(60., 110.))], &mut items);
    refresh(&mut items);
    let refreshed = items.clone();
    show(mouse(110., false), &mut items);
    assert_eq!(items, refreshed);
}

#[test]
fn refreshing_a_queue_cannot_move_a_different_record() {
    refresh_during_drag(|items| {
        items.remove(0);
    });
    refresh_during_drag(|items| items.swap(0, 1));
}

/// Grab the second of four rows, change the labels frame by frame and drop it one row lower.
fn relabel_during_drag(steps: &[[&str; 4]]) -> Vec<String> {
    let ctx = Context::default();
    let mut items = ["A 1%", "B 1%", "C 1%", "D 1%"].map(String::from);
    let show = |events, items: &mut [String]| {
        frame(&ctx, events, |ui| {
            ui.add(ReorderList::new("order", items));
        });
    };
    show(vec![], &mut items);
    show(mouse(65., true), &mut items);
    show(vec![Event::PointerMoved(pos2(60., 110.))], &mut items);
    for labels in steps {
        items = labels.map(String::from);
        show(vec![], &mut items);
    }
    show(mouse(110., false), &mut items);
    items.to_vec()
}

#[test]
fn live_labels_do_not_cancel_a_drag() {
    let items = relabel_during_drag(&[
        ["A 2%", "B 1%", "C 1%", "D 1%"],
        ["A 3%", "B 2%", "C 2%", "D 1%"],
    ]);
    assert_eq!(items, ["A 3%", "C 2%", "B 2%", "D 1%"]);
}

#[test]
fn a_queue_that_moves_after_a_label_update_cancels_the_drag() {
    let moved = ["B 2%", "A 2%", "C 2%", "D 1%"];
    let items = relabel_during_drag(&[["A 2%", "B 2%", "C 2%", "D 1%"], moved]);
    assert_eq!(items, moved);
}

fn disable_open_popup(open: Vec<Event>, pick: Vec<Event>, mut add: impl FnMut(&mut Ui, bool)) {
    let ctx = still();
    for events in [vec![], open, vec![], vec![]] {
        frame(&ctx, events, |ui| add(ui, true));
    }
    assert!(egui::Popup::is_any_open(&ctx));
    frame(&ctx, vec![], |ui| add(ui, false));
    assert!(!egui::Popup::is_any_open(&ctx));
    frame(&ctx, pick, |ui| add(ui, false));
}

#[test]
fn disabled_dropdown_rejects_an_open_popup_click() {
    let mut index = 0;
    disable_open_popup(click(50., 20.), click(60., 105.), |ui, enabled| {
        if !enabled {
            ui.disable();
        }
        dropdown(
            ui,
            "lang",
            rect(20., 0., 200., 40.),
            "Language",
            &["A", "B", "C"],
            &mut index,
        );
    });
    assert_eq!(index, 0);
}

#[test]
fn turning_off_the_menu_owner_blocks_open_actions() {
    disable_open_popup(click(60., 20.), click(80., 101.), |ui, enabled| {
        let kind = if enabled { Kind::Alt } else { Kind::Off };
        let owner = ui.add(Field::new("menu").button("Menu", kind));
        let chosen = Menu::new(&["A", "B", "C"]).on_click().show(ui, &owner);
        assert_eq!(chosen, None);
    });
}

#[test]
fn disabling_folded_tabs_blocks_the_open_menu() {
    let mut selected = 0;
    let tabs = [
        Tab::new(0, "Alpha"),
        Tab::new(1, "Bravo"),
        Tab::new(2, "Charlie"),
    ];
    disable_open_popup(click(40., 22.), click(90., 100.), |ui, enabled| {
        ui.set_max_width(85.);
        ui.add_enabled(
            enabled,
            Tabs::new("items", &tabs, &mut selected).variant(TabVariant::Plain),
        );
    });
    assert_eq!(selected, 0);
}

fn check_editor(mut add: impl FnMut(&mut Ui, bool, &mut String) -> egui::Response) {
    let ctx = Context::default();
    let mut value = String::new();
    for events in [vec![], click(90., 19.), vec![]] {
        frame(&ctx, events, |ui| {
            add(ui, true, &mut value);
        });
    }
    assert!(ctx.memory(|m| m.focused().is_some()));
    let mut changed = false;
    frame(&ctx, vec![Event::Text("x".into())], |ui| {
        let response = add(ui, false, &mut value);
        assert!(!response.enabled());
        changed |= response.changed();
    });
    assert!(
        value.is_empty() && !changed,
        "disabled editor contains {value:?}, changed={changed}"
    );
}

#[test]
fn control_rejects_text_on_disable() {
    check_editor(|ui, enabled, value| {
        Control::new("x", rect(0., 0., 300., 38.))
            .enabled(enabled)
            .text_field(ui, "Name", value, false)
    });
}

#[test]
fn field_rejects_text_on_disable() {
    check_editor(|ui, enabled, value| {
        ui.add_enabled(enabled, Field::new("x").input("Name", value, false))
    });
}

#[test]
fn search_rejects_text_on_disable() {
    check_editor(|ui, enabled, value| ui.add_enabled(enabled, Search::new("x", value, "Search")));
}

#[test]
fn escape_while_a_pin_digit_has_focus_cancels_the_pad() {
    let ctx = still();
    let mut pin = String::from("12");
    let mut cancelled = false;
    for events in [vec![], key(Key::Tab), vec![], key(Key::Escape)] {
        frame(&ctx, events, |ui| {
            cancelled |= PinPad::new("pair", &mut pin).show(ui).cancelled;
        });
    }
    assert_eq!(pin, "12");
    assert!(cancelled);
}

#[test]
fn filmstrip_reports_selection_correction() {
    let ctx = still();
    let mut selected = 2;
    let mut changed = false;
    frame(&ctx, vec![], |ui| {
        ui.add(Filmstrip::new("shots", &[None; 3], &mut selected));
    });
    frame(&ctx, vec![], |ui| {
        changed |= ui
            .add(Filmstrip::new("shots", &[None; 2], &mut selected))
            .changed();
    });
    assert_eq!(selected, 1);
    assert!(changed);
    frame(&ctx, vec![], |ui| {
        assert!(
            !ui.add(Filmstrip::new("shots", &[None; 2], &mut selected))
                .changed()
        );
    });
    selected = 2;
    frame(&ctx, vec![], |ui| {
        assert!(
            !ui.add_enabled(false, Filmstrip::new("shots", &[None; 2], &mut selected))
                .changed()
        );
    });
    assert_eq!(selected, 2);
}

#[test]
fn hidden_toast_waits_for_first_display() {
    let ctx = still();
    let mut stack = ToastStack::new();
    stack.push("Saved", Duration::from_secs(2));
    timed(&ctx, 0., vec![], |ui| {
        ui.add_space(900.);
        stack.show(ui);
    });
    timed(&ctx, 3., vec![], |ui| stack.show(ui));
    assert_eq!(stack.len(), 1);
    timed(&ctx, 5.1, vec![], |ui| stack.show(ui));
    assert!(stack.is_empty());
}

#[test]
fn restoring_style_preserves_dark_and_light_animation_times() {
    let ctx = Context::default();
    ctx.style_mut_of(egui::Theme::Light, |s| {
        s.animation_time = 0.1;
        s.scroll_animation.points_per_second = 700.;
    });
    ctx.style_mut_of(egui::Theme::Dark, |s| s.animation_time = 0.2);
    let settings = || {
        [egui::Theme::Light, egui::Theme::Dark].map(|theme| {
            let style = ctx.style_of(theme);
            (style.animation_time, style.scroll_animation)
        })
    };
    let original = settings();
    Theme {
        motion: Motion::OFF,
        ..Default::default()
    }
    .install(&ctx);
    assert_eq!(settings(), [(0., egui::style::ScrollAnimation::none()); 2]);
    Theme::default().install(&ctx);
    assert_eq!(settings(), original);
}

#[test]
fn stepper_accessibility_handles_a_large_index() {
    let ctx = Context::default();
    ctx.enable_accesskit();
    let output = frame(&ctx, vec![], |ui| {
        ui.add(Stepper::new("steps", &["A", "B"], usize::MAX));
    });
    let update = output.platform_output.accesskit_update.unwrap();
    assert!(
        update
            .nodes
            .iter()
            .flat_map(|(_, node)| [node.label(), node.value()])
            .flatten()
            .any(|text| text.trim() == "2/2")
    );
}
