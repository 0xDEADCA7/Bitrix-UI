use bitrix_ui::*;
use egui::{
    Context, Event, FontFamily, FontId, Id, Key, Modifiers, PointerButton, RawInput, Ui, pos2,
};

fn frame(ctx: &Context, events: Vec<Event>, draw: impl FnMut(&mut Ui)) -> egui::FullOutput {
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
fn click(x: f32, y: f32) -> Vec<Event> {
    let pos = pos2(x, y);
    let button = |pressed| Event::PointerButton {
        pos,
        button: PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    };
    vec![Event::PointerMoved(pos), button(true), button(false)]
}
fn key(key: Key) -> Vec<Event> {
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
fn fonts_preserve_fallbacks_and_both_packs_cover_all_symbols() {
    let ctx = Context::default();
    let mut defs = egui::FontDefinitions::default();
    let fallback = defs.families[&FontFamily::Proportional].clone();
    register_fonts(&mut defs);
    register_fonts(&mut defs);
    assert_eq!(&defs.families[&FontFamily::Proportional][1..], fallback);
    ctx.set_fonts(defs);
    frame(&ctx, vec![], |ui| {
        ui.ctx().fonts_mut(|f| {
            for face in [
                Typeface::Geist,
                Typeface::Manrope,
                Typeface::Onest,
                Typeface::Mono,
            ] {
                assert!(
                    f.has_glyphs(&FontId::new(16., face.family()), "Привет München Łódź"),
                    "{face:?}"
                );
            }
            for name in ["bitrix.tabler", "bitrix.phosphor"] {
                let font = FontId::new(22., FontFamily::Name(name.into()));
                for n in 0..=Icon::Lock as u32 {
                    assert!(
                        f.has_glyph(&font, char::from_u32(0xe000 + n).unwrap()),
                        "{name} {n}"
                    );
                }
            }
        });
    });
}

#[test]
fn context_settings_are_isolated() {
    let a = Context::default();
    let b = Context::default();
    IconSet::Tabler.install(&a);
    Effects {
        toggle: Easing::Smooth,
        ..Default::default()
    }
    .install(&a);
    assert_eq!(IconSet::current(&a), IconSet::Tabler);
    assert_eq!(IconSet::current(&b), IconSet::Bitrix);
    assert_eq!(Effects::current(&a).toggle, Easing::Smooth);
    assert_eq!(Effects::current(&b).toggle, Easing::Linear);
    let fast = Motion::default().speed(2.0);
    assert_eq!(fast.progress, 0.125);
    assert_eq!(fast.pulse, 4.8);
    assert_eq!(fast.speed(f32::NAN).pulse, 0.);
}

#[test]
fn curves_retarget_without_a_jump_and_zero_duration_resets_history() {
    for curve in [
        Easing::Linear,
        Easing::EaseIn,
        Easing::EaseOut,
        Easing::Smooth,
    ] {
        let ctx = Context::default();
        let value = |time, target, duration| {
            let mut out = 0.0;
            let mut frame = ctx.run_ui(
                RawInput {
                    time: Some(time),
                    ..Default::default()
                },
                |ui| {
                    out = curve.animate(ui.ctx(), Id::unique("x"), target, duration);
                },
            );
            frame.textures_delta.clear();
            out
        };
        assert_eq!(value(0., 0., 1.), 0.);
        assert_eq!(value(1., 1., 1.), 0.);
        assert_eq!(value(1.5, 0., 1.), curve.sample(0.5));
        assert_eq!(value(1.6, 1., 0.), 1.);
        assert_eq!(value(1.7, 1., 1.), 1.);
        assert_eq!(value(1.8, 0., f32::NAN), 0.);
    }
}

#[test]
fn repeated_labels_keep_distinct_state_and_ignore_disabled_clicks() {
    let ctx = Context::default();
    let mut a = false;
    let mut b = false;
    let mut changed = 0;
    for (enabled, events) in [
        (true, vec![]),
        (true, click(60., 80.)),
        (false, click(60., 80.)),
    ] {
        frame(&ctx, events, |ui| {
            let x = Control::new(1, rect(10., 10., 140., 36.)).checkbox(ui, "Copy", &mut a);
            let y = Control::new(2, rect(10., 62., 140., 36.))
                .enabled(enabled)
                .checkbox(ui, "Copy", &mut b);
            assert_ne!(x.id, y.id);
            changed += usize::from(y.changed());
        });
    }
    assert!(!a && b);
    assert_eq!(changed, 1);
}

#[test]
fn keyboard_activation_survives_label_change() {
    let ctx = Context::default();
    let mut on = false;
    let c = Control::new("opt", rect(10., 10., 180., 40.));
    frame(&ctx, vec![], |ui| {
        c.checkbox(ui, "Share", &mut on).request_focus()
    });
    frame(&ctx, key(Key::Space), |ui| {
        assert!(c.checkbox(ui, "Поделиться", &mut on).changed());
    });
    assert!(on);
}

#[test]
fn slider_handles_reverse_range_and_keyboard_bounds() {
    let ctx = Context::default();
    let mut v = 5.0;
    for (events, expected) in [
        (vec![], 5.),
        (key(Key::ArrowRight), 4.),
        (key(Key::End), 0.),
        (key(Key::Home), 10.),
    ] {
        frame(&ctx, events, |ui| {
            Control::new("v", rect(10., 10., 180., 40.))
                .slider(ui, "Rate", &mut v, 10.0..=0.0, 1.0)
                .request_focus();
        });
        assert!((v - expected).abs() < 0.0001, "{v} vs {expected}");
    }
}

#[test]
fn tabs_change_by_click_and_wrap_with_arrow_keys() {
    let ctx = Context::default();
    let mut selected = 0;
    let c = Control::new("tabs", rect(0., 10., 300., 40.));
    for (events, expected) in [
        (vec![], 0),
        (click(245., 30.), 2),
        (key(Key::ArrowRight), 0),
    ] {
        frame(&ctx, events, |ui| {
            c.tabs(ui, &["A", "B", "C"], &mut selected);
        });
        assert_eq!(selected, expected);
    }
}

#[test]
fn narrow_panels_tessellate_and_empty_lists_do_nothing() {
    let ctx = Context::default();
    let mut selected = 4;
    let output = frame(&ctx, vec![], |ui| {
        let area = rect(8., 8., 140., 140.);
        assert!(!Control::new("t", area).tabs(ui, &[], &mut selected));
        assert!(!dropdown(ui, "d", area, "Items", &[], &mut selected));
        PinStyle {
            count: 8,
            mask: Some('•'),
            ..Default::default()
        }
        .paint(ui.painter(), rect(8., 156., 140., 32.), "ё234", true);
        progress_in(ui, 0, area, f32::NAN);
        progress_in(ui, 1, rect(154., 8., 160., 140.), 1.8);
        done_in(ui, rect(8., 200., 140., 140.), "Готово");
        waiting_in(ui, rect(154., 200., 140., 140.), "Waiting");
        failed_in(
            ui,
            rect(8., 350., 140., 140.),
            "Ошибка",
            "Повторите попытку",
        );
        Qr::new("https://example.org")
            .unwrap()
            .paint(ui.painter(), rect(154., 350., 140., 140.));
    });
    assert_eq!(selected, 4);
    let meshes = ctx.tessellate(output.shapes, output.pixels_per_point);
    assert!(!meshes.is_empty());
    for m in meshes {
        if let egui::epaint::Primitive::Mesh(mesh) = m.primitive {
            assert!(mesh.vertices.iter().all(|v| v.pos.is_finite()));
        }
    }
}

#[test]
fn continuous_progress_does_not_stall_during_ease_in() {
    let ctx = Context::default();
    let mut visible = 0.0;
    for i in 0..=60 {
        let mut frame = ctx.run_ui(
            RawInput {
                time: Some(i as f64 / 60.0),
                ..Default::default()
            },
            |ui| {
                let next =
                    Easing::EaseIn.animate(ui.ctx(), Id::unique("upload"), i as f32 / 60.0, 0.25);
                assert!(next >= visible);
                visible = next;
            },
        );
        frame.textures_delta.clear();
    }
    assert!(visible > 0.70);
}
