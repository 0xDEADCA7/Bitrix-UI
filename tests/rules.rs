//! Rules of the design system that hold for every component, not for a single one.
mod common;
use bitrix_ui::{Theme, *};
use common::{click, frame, key};
use egui::{
    Color32, Context, Event, FullOutput, Key, Modifiers, PointerButton, RawInput, Shape, Ui, pos2,
    text::LayoutSection,
};

fn context(motion: Motion) -> Context {
    let ctx = Context::default();
    Theme {
        motion,
        ..Default::default()
    }
    .install(&ctx);
    ctx
}

fn fills(output: &FullOutput) -> Vec<Color32> {
    let fill = |shape: &egui::epaint::ClippedShape| match &shape.shape {
        Shape::Rect(r) if r.fill != Color32::TRANSPARENT => Some(r.fill),
        _ => None,
    };
    output.shapes.iter().filter_map(fill).collect()
}

/// First formatting section of the text that says `words`.
fn section<'a>(output: &'a FullOutput, words: &str) -> &'a LayoutSection {
    let found = output.shapes.iter().find_map(|shape| match &shape.shape {
        Shape::Text(t) if t.galley.text() == words => Some(&t.galley.job.sections[0]),
        _ => None,
    });
    found.unwrap_or_else(|| panic!("{words} is not painted"))
}

#[test]
fn pin_follows_the_tokens_of_a_card() {
    let mut pin = "1".to_owned();
    let ink = Color32::from_rgb(200, 210, 220);
    let output = frame(&context(Motion::OFF), vec![], |ui| {
        let tokens = Tokens {
            ink,
            ..Tokens::current(ui)
        };
        tokens.scope(ui, |ui| {
            Card::new().show(ui, |ui| ui.add(PinPad::new("pin", &mut pin)));
        });
    });
    let fills = fills(&output);
    // The card, ten digits and one filled cell. Cancel and Backspace have no plate of their own.
    assert_eq!(fills[0], SURFACE);
    assert_eq!(fills[1..], [RAISED; 11]);
    assert_eq!(section(&output, "7").format.color, ink);
}

#[test]
fn only_the_primary_button_moves_a_slider() {
    let drag = |button| {
        let ctx = context(Motion::OFF);
        let mut value = 0.0;
        let place = pos2(200.0, 20.0);
        let press = Event::PointerButton {
            pos: place,
            button,
            pressed: true,
            modifiers: Modifiers::NONE,
        };
        let steps = [
            vec![],
            vec![Event::PointerMoved(place), press],
            vec![Event::PointerMoved(pos2(260.0, 20.0))],
            // The slider must not take the focus either.
            key(Key::ArrowRight),
        ];
        for events in steps {
            frame(&ctx, events, |ui| {
                ui.add(Field::new("speed").slider("Speed", &mut value, 0.0..=1.0, 0.0));
            });
        }
        value
    };
    assert!(drag(PointerButton::Primary) > 0.5);
    assert_eq!(drag(PointerButton::Secondary), 0.0);
    assert_eq!(drag(PointerButton::Middle), 0.0);
}

/// Opacity of the most transparent plate in the first frame of an open list.
fn first_opacity(ctx: &Context) -> u8 {
    let mut selected = 0;
    let mut show = |time, events| {
        let input = RawInput {
            screen_rect: Some(rect(0.0, 0.0, W, H)),
            time: Some(time),
            events,
            ..Default::default()
        };
        let area = rect(20.0, 0.0, 200.0, 40.0);
        let mut output = ctx.run_ui(input, |ui| {
            dropdown(ui, "list", area, "Language", &["A", "B"], &mut selected);
        });
        output.textures_delta.clear();
        output
    };
    (0..3).for_each(|i| drop(show(f64::from(i) * 0.02, vec![])));
    show(0.06, click(50.0, 20.0));
    let output = show(0.08, vec![]);
    assert!(egui::Popup::is_any_open(ctx));
    fills(&output).iter().map(Color32::a).min().unwrap()
}

#[test]
fn popups_appear_at_once_without_motion() {
    assert!(first_opacity(&context(Motion::default())) < 255);
    assert_eq!(first_opacity(&context(Motion::OFF)), 255);
}

#[test]
fn motion_returns_the_animation_of_egui_chosen_by_the_host() {
    let ctx = Context::default();
    let time = || ctx.global_style().animation_time;
    let install = |motion| {
        Theme {
            motion,
            ..Default::default()
        }
        .install(&ctx);
    };
    ctx.all_styles_mut(|style| style.animation_time = 0.3);
    install(Motion::default());
    assert_eq!(time(), 0.3);
    for _ in 0..2 {
        install(Motion::OFF);
        assert_eq!(time(), 0.0);
        assert_eq!(ctx.global_style().scroll_animation.duration.max, 0.0);
    }
    install(Motion::default());
    assert_eq!(time(), 0.3);
}

#[test]
fn hint_of_an_input_does_not_depend_on_the_system_theme() {
    for system_theme in [egui::Theme::Dark, egui::Theme::Light] {
        let ctx = context(Motion::OFF);
        let mut value = String::new();
        let input = RawInput {
            screen_rect: Some(rect(0.0, 0.0, W, H)),
            system_theme: Some(system_theme),
            ..Default::default()
        };
        let mut output = ctx.run_ui(input, |ui| {
            ui.add(Field::new("name").input("Name", &mut value, false));
        });
        output.textures_delta.clear();
        // The weakened muted color, as egui draws it in its dark theme.
        let weak = MUTED.gamma_multiply(egui::Visuals::dark().weak_text_alpha);
        assert_eq!(section(&output, "Name").format.color, weak);
    }
}

/// What a screen reader gets: names and values of all nodes.
fn heard(draw: impl FnMut(&mut Ui)) -> Vec<String> {
    let ctx = context(Motion::OFF);
    ctx.enable_accesskit();
    let output = frame(&ctx, vec![], draw);
    let update = output.platform_output.accesskit_update.unwrap();
    let node = |(_, node): &(_, egui::accesskit::Node)| {
        let words = [node.label(), node.value()];
        words.into_iter().flatten().collect::<Vec<_>>().join(": ")
    };
    update.nodes.iter().map(node).collect()
}

#[test]
fn screen_reader_hears_the_choice_of_a_list() {
    let mut selected = 1;
    let heard = heard(|ui| {
        let area = rect(0.0, 0.0, 200.0, 40.0);
        let options = ["Русский", "English"];
        dropdown(ui, "language", area, "Язык", &options, &mut selected);
    });
    assert!(heard.contains(&"Язык: English".to_owned()), "{heard:?}");
}

#[test]
fn screen_reader_hears_charts_and_transfers() {
    let values = [0.2, 0.8];
    let heard = heard(|ui| {
        ui.add(Spectrum::new("spectrum", &values).label("Громкость"));
        ui.add(Sparkline::new("trend", &values).label("Скорость"));
        ui.add(ActivityGrid::new("days", &[1; 14], 7, 2).label("Активность"));
        Control::new("bar", rect(0.0, 300.0, 100.0, 6.0)).progress_bar(ui, 0.4);
        progress_in(ui, "file", rect(0.0, 320.0, 80.0, 80.0), 0.62);
        // Two equal captions in different places are two different nodes.
        waiting_in(ui, rect(100.0, 320.0, 80.0, 80.0), "Соединяемся");
        waiting_in(ui, rect(200.0, 320.0, 80.0, 80.0), "Соединяемся");
        done_in(ui, rect(0.0, 420.0, 80.0, 80.0), "Готово");
        failed_in(ui, rect(100.0, 420.0, 80.0, 80.0), "Ошибка", "Нет сети");
    });
    let expected = [
        "Громкость",
        "Скорость",
        "Активность",
        "40%",
        "62%",
        "Готово",
        "Ошибка Нет сети",
    ];
    for words in expected {
        assert!(heard.iter().any(|h| h == words), "{words}: {heard:?}");
    }
    let waiting = heard.iter().filter(|h| *h == "Соединяемся");
    assert_eq!(waiting.count(), 2);
}
