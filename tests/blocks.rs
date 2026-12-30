//! Blocks of a screen: cards, rows of settings, a place for files and a line of tiles.
mod common;
use bitrix_ui::*;
use common::{click, frame, key};
use egui::{Color32, Context, FullOutput, HoveredFile, Key, RawInput, Rect, Shape, Ui, ViewportId};
use std::time::Duration;

fn context(motion: Motion) -> Context {
    let ctx = Context::default();
    Theme {
        motion,
        ..Default::default()
    }
    .install(&ctx);
    ctx
}
fn still() -> Context {
    context(Motion::OFF)
}

/// Filled rectangles in painting order.
fn fills(output: &FullOutput) -> Vec<(Rect, Color32)> {
    let shapes = output.shapes.iter();
    let fill = |shape: &egui::epaint::ClippedShape| match &shape.shape {
        Shape::Rect(r) if r.fill != Color32::TRANSPARENT => Some((r.rect, r.fill)),
        _ => None,
    };
    shapes.filter_map(fill).collect()
}

/// Words with their places, in painting order.
fn words(output: &FullOutput) -> Vec<(String, Rect)> {
    let shapes = output.shapes.iter();
    let words = |shape: &egui::epaint::ClippedShape| match &shape.shape {
        Shape::Text(t) => Some((
            t.galley.text().to_owned(),
            t.galley.rect.translate(t.pos.to_vec2()),
        )),
        _ => None,
    };
    shapes.filter_map(words).collect()
}

fn repaint_delay(output: &FullOutput) -> Duration {
    output.viewport_output[&ViewportId::ROOT].repaint_delay
}

/// A frame at the given time, optionally with a file held over the window.
fn timed(ctx: &Context, time: f64, holds_file: bool, draw: impl FnMut(&mut Ui)) -> FullOutput {
    let file = holds_file.then(HoveredFile::default);
    let mut output = ctx.run_ui(
        RawInput {
            screen_rect: Some(rect(0., 0., W, H)),
            time: Some(time),
            hovered_files: file.into_iter().collect(),
            ..Default::default()
        },
        draw,
    );
    output.textures_delta.clear();
    output
}

#[test]
fn setting_leaves_the_right_edge_to_the_control() {
    let mut rows = vec![];
    let output = frame(&still(), vec![], |ui| {
        ui.set_max_width(FULL);
        rows.clear();
        Card::new().rows().show(ui, |ui| {
            rows.push(Setting::new("Язык").control(148.0).show(ui));
            let speed = Setting::new("Скорость").note("Чтобы интернета хватало и остальным");
            rows.push(speed.control(148.0).show(ui));
        });
    });
    let (card, color) = fills(&output)[0];
    assert_eq!(color, SURFACE);
    // A row of 56, a row of 72 and nothing between or around them.
    assert_eq!((card.width(), card.height()), (FULL, 56.0 + 72.0));
    for row in &rows {
        assert_eq!((row.width(), row.height()), (148.0, 38.0));
        assert_eq!(row.right(), card.right() - 24.0);
    }
    assert_eq!(rows[0].center().y, card.top() + 28.0);
    assert_eq!(rows[1].center().y, card.top() + 56.0 + 36.0);
    for (words, place) in words(&output) {
        assert_eq!(place.left(), card.left() + 24.0, "{words}");
        assert!(place.right() <= rows[0].left() - GAP, "{words}");
        assert!(card.contains_rect(place), "{words}");
    }
}

#[test]
fn controls_on_a_card_do_not_merge_with_it() {
    let mut value = String::new();
    let output = frame(&still(), vec![], |ui| {
        let before = Tokens::current(ui);
        Card::new().show(ui, |ui| {
            ui.add(Field::new("open").button("Открыть", Kind::Alt));
            ui.add(Field::new("name").input("Имя", &mut value, false));
            let inside = Tokens::current(ui);
            assert_ne!(inside.surface, inside.border);
        });
        assert_eq!(Tokens::current(ui), before);
        ui.add(Field::new("plain").input("Имя", &mut value, false));
    });
    let colors: Vec<_> = fills(&output).iter().map(|fill| fill.1).collect();
    assert_eq!(colors, [SURFACE, RAISED, RAISED, SURFACE]);
}

#[test]
fn control_in_a_setting_takes_the_click() {
    let ctx = still();
    let mut on = false;
    let mut after = |events| {
        frame(&ctx, events, |ui| {
            ui.set_max_width(FULL);
            let place = Setting::new("Субтитры").control(44.0).show(ui);
            switch(ui, place.right_center(), &mut on, "Субтитры");
        });
        on
    };
    after(vec![]);
    assert!(!after(click(100.0, 28.0)));
    assert!(after(click(FULL - 20.0, 28.0)));
    // The row itself is not a stop of the Tab key.
    after(key(Key::Tab));
    assert!(!after(key(Key::Enter)));
}

#[test]
fn drop_zone_opens_with_mouse_and_keyboard() {
    let ctx = still();
    let mut clicks = 0;
    let mut draw = |ui: &mut Ui| {
        let zone = DropZone::new("files", "Перетащите файлы").note("или выберите");
        clicks += usize::from(ui.add(zone).clicked());
    };
    frame(&ctx, vec![], &mut draw);
    frame(&ctx, click(200.0, 50.0), &mut draw);
    frame(&ctx, key(Key::Tab), &mut draw);
    frame(&ctx, key(Key::Enter), &mut draw);
    frame(&ctx, vec![], &mut draw);
    assert_eq!(clicks, 2);

    let ctx = still();
    let mut draw = |ui: &mut Ui| {
        let zone = ui.add_enabled(false, DropZone::new("files", "Перетащите файлы"));
        assert!(!zone.clicked());
    };
    frame(&ctx, vec![], &mut draw);
    frame(&ctx, click(200.0, 50.0), &mut draw);
    frame(&ctx, vec![], &mut draw);
}

#[test]
fn drop_zone_lights_up_only_while_files_are_over_the_window() {
    let ctx = still();
    let zone = |ui: &mut Ui| {
        ui.add(DropZone::new("files", "Перетащите файлы"));
    };
    let color = |time, holds_file| fills(&timed(&ctx, time, holds_file, zone))[0].1;
    assert_eq!(color(0.0, false), SURFACE);
    assert_eq!(color(0.1, true), RAISED);
    assert_eq!(color(0.2, false), SURFACE);

    // A disabled one does not promise to take the files.
    let output = timed(&still(), 0.0, true, |ui| {
        ui.add_enabled(false, DropZone::new("files", "Перетащите файлы"));
    });
    assert_ne!(fills(&output)[0].1, RAISED);

    // With motion on the change is gradual and then stops.
    let ctx = context(Motion::default());
    timed(&ctx, 0.0, false, zone);
    timed(&ctx, 0.02, true, zone);
    let color = fills(&timed(&ctx, 0.1, true, zone))[0].1;
    assert!(color != SURFACE && color != RAISED);
    timed(&ctx, 1.0, true, zone);
    assert_eq!(fills(&timed(&ctx, 2.0, true, zone))[0].1, RAISED);
    // egui itself repaints while files are held, so rest begins after they leave.
    (3..6).for_each(|i| drop(timed(&ctx, f64::from(i), false, zone)));
    let output = timed(&ctx, 6.0, false, zone);
    assert_eq!(fills(&output)[0].1, SURFACE);
    assert_eq!(repaint_delay(&output), Duration::MAX);
}

#[test]
fn drop_zone_keeps_its_words_inside() {
    let long = "Перетащите сюда видео, музыку, картинки или целую папку с файлами";
    for width in [200.0, FULL] {
        let output = frame(&still(), vec![], |ui| {
            ui.set_max_width(width);
            ui.add(DropZone::new("files", long).note(long));
        });
        let area = fills(&output)[0].0;
        assert_eq!((area.width(), area.height()), (width, 108.0));
        for (words, place) in words(&output) {
            assert!(
                area.shrink2(egui::vec2(24.0, 0.0)).contains_rect(place),
                "{words}"
            );
            assert!((place.center().x - area.center().x).abs() < 1.0, "{words}");
        }
    }
}

/// How bright each tile is, from zero to one.
fn tiles(output: &FullOutput) -> Vec<f32> {
    let from = f32::from(RAISED.r());
    let light = |color: Color32| (f32::from(color.r()) - from) / (f32::from(TEXT.r()) - from);
    fills(output).iter().map(|fill| light(fill.1)).collect()
}

#[test]
fn tiles_show_the_share_and_fill_the_width() {
    let show = |part, width| {
        frame(&still(), vec![], |ui| {
            ui.set_max_width(width);
            ui.add(TileProgress::new("task", part));
        })
    };
    let output = show(Some(0.5), FULL);
    let light = tiles(&output);
    // 26 tiles of 12 with gaps of 3, widened to reach both edges.
    assert_eq!(light.len(), 26);
    assert!(light[..13].iter().all(|&light| light == 1.0));
    assert!(light[13..].iter().all(|&light| light == 0.0));
    let row = fills(&output);
    let (first, last) = (row[0].0, row[25].0);
    assert_eq!(first.height(), 12.0);
    assert!((last.right() - first.left() - FULL).abs() < 0.01);

    for (part, sum) in [(0.0, 0.0), (1.0, 26.0), (7.0, 26.0), (-1.0, 0.0)] {
        assert_eq!(tiles(&show(Some(part), FULL)).iter().sum::<f32>(), sum);
    }
    assert_eq!(tiles(&show(Some(f32::NAN), FULL)).iter().sum::<f32>(), 0.0);
}

#[test]
fn wave_runs_only_while_the_share_is_unknown() {
    let ctx = context(Motion::default());
    let mut part = None;
    let mut show = |time, next| {
        part = next;
        timed(&ctx, time, false, |ui| {
            ui.add(TileProgress::new("task", part));
        })
    };
    // The first frames also carry the repaint asked for by the new theme.
    (0..3).for_each(|_| drop(show(0.5, None)));
    let first = show(1.0, None);
    assert_eq!(repaint_delay(&first), Duration::from_millis(33));
    assert_ne!(tiles(&first), tiles(&show(1.5, None)));
    show(2.0, Some(0.5));
    show(3.0, Some(0.5));
    assert_eq!(repaint_delay(&show(4.0, Some(0.5))), Duration::MAX);
}

#[test]
fn wave_stands_still_without_motion() {
    let calm = WidgetStyle {
        duration: Some(0.0),
        ..Default::default()
    };
    let cases = [
        (still(), WidgetStyle::default()),
        (context(Motion::default()), calm),
    ];
    for (ctx, style) in cases {
        let show = |time| {
            timed(&ctx, time, false, |ui| {
                ui.add(TileProgress::new("task", None).style(style));
            })
        };
        let first = tiles(&show(1.0));
        show(2.0);
        let last = show(3.0);
        assert_eq!(first, tiles(&last));
        assert_eq!(repaint_delay(&last), Duration::MAX);
        // It must not look like an empty or a finished bar.
        assert!(first.iter().any(|&light| light > 0.5));
        assert!(first.iter().any(|&light| light < 0.1));
    }
}

#[test]
fn hidden_wave_does_not_repaint() {
    let ctx = context(Motion::default());
    let draw = |ui: &mut Ui| {
        ui.add_space(2.0 * H);
        ui.add(TileProgress::new("task", None));
    };
    (0..3).for_each(|i| drop(timed(&ctx, f64::from(i), false, draw)));
    assert_eq!(repaint_delay(&timed(&ctx, 4.0, false, draw)), Duration::MAX);
}

#[test]
fn button_fits_its_words() {
    let mut areas = vec![];
    let output = frame(&still(), vec![], |ui| {
        ui.set_max_width(FULL);
        areas.clear();
        ui.horizontal_wrapped(|ui| {
            for label in ["Открыть", "Показать в папке", "Повторить загрузку", "Ещё"]
            {
                let button = Field::new(label).fit().button(label, Kind::Alt);
                areas.push(ui.add(button).rect);
            }
        });
    });
    for ((words, place), area) in words(&output).iter().zip(&areas) {
        assert!(
            (area.width() - place.width() - 32.0).abs() <= 1.0,
            "{words}"
        );
        assert_eq!(area.height(), 38.0);
        assert!(area.right() <= FULL);
    }
    // The last button has no room left and goes to the next line.
    assert_eq!(areas[0].top(), areas[1].top());
    assert!(areas[3].top() > areas[0].top());
}

#[test]
fn narrow_places_are_harmless() {
    for width in [0.0, 1.0, 30.0] {
        frame(&still(), vec![], |ui| {
            ui.set_max_width(width);
            let place = Setting::new("Язык")
                .note("Пояснение")
                .control(148.0)
                .show(ui);
            assert!(place.width() <= width);
            Card::new().show(ui, |ui| Setting::new("Язык").show(ui));
            ui.add(DropZone::new("files", "Перетащите файлы"));
            ui.add(TileProgress::new("task", Some(0.5)));
            ui.add(Field::new("fit").fit().button("Открыть", Kind::Alt));
        });
    }
}

#[test]
fn screen_reader_hears_the_state() {
    let ctx = still();
    ctx.enable_accesskit();
    let output = frame(&ctx, vec![], |ui| {
        Setting::new("Язык").note("Для субтитров").show(ui);
        ui.add(DropZone::new("files", "Перетащите файлы").note("или выберите"));
        ui.add(TileProgress::new("known", Some(0.62)).label("Загрузка"));
        ui.add(TileProgress::new("unknown", None).label("Подготовка"));
    });
    let update = output.platform_output.accesskit_update.unwrap();
    let heard: Vec<_> = update
        .nodes
        .iter()
        .filter_map(|(_, node)| node.label().or(node.value()))
        .collect();
    for words in [
        "Язык Для субтитров",
        "Перетащите файлы или выберите",
        "Загрузка 62%",
        "Подготовка",
    ] {
        assert!(heard.contains(&words), "{words}: {heard:?}");
    }
}

#[test]
fn style_changes_the_size_of_a_card_and_of_a_setting() {
    let size = |width, height| WidgetStyle {
        width: Some(width),
        height: Some(height),
        ..Default::default()
    };
    let (mut card, mut place) = (egui::Rect::NOTHING, egui::Rect::NOTHING);
    frame(&Context::default(), vec![], |ui| {
        let before = ui.cursor().min;
        Card::new().style(size(200.0, 150.0)).show(ui, |ui| {
            let row = Setting::new("Title").control(40.0);
            place = row.style(size(120.0, 80.0)).show(ui);
        });
        card = egui::Rect::from_min_max(before, ui.min_rect().max);
    });
    assert_eq!(card.size(), egui::vec2(200.0, 150.0));
    let row = card.min + egui::Vec2::splat(Metrics::default().card_padding);
    assert_eq!(place.right_center(), row + egui::vec2(120.0, 40.0));
}
