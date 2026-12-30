mod common;
use bitrix_ui::*;
use common::{click, frame, key};
use egui::{
    Color32, ColorImage, Context, Event, FullOutput, Key, Modifiers, PointerButton, Rect, Shape,
    TextureHandle, Ui, load::SizedTexture, pos2, vec2,
};

const COVER: f32 = 150.0;

fn window() -> Context {
    let ctx = Context::default();
    let motion = Motion::OFF;
    Theme {
        motion,
        ..Default::default()
    }
    .install(&ctx);
    ctx
}

fn texture(ctx: &Context, size: [usize; 2]) -> TextureHandle {
    let image = ColorImage::filled(size, Color32::GRAY);
    ctx.load_texture("picture", image, Default::default())
}

fn secondary_click(x: f32, y: f32) -> Vec<Event> {
    let pos = pos2(x, y);
    let event = |pressed| Event::PointerButton {
        pos,
        button: PointerButton::Secondary,
        pressed,
        modifiers: Modifiers::NONE,
    };
    vec![Event::PointerMoved(pos), event(true), event(false)]
}

fn poster(ui: &mut Ui, picture: Option<SizedTexture>) -> egui::Response {
    let style = WidgetStyle {
        width: Some(COVER),
        ..Default::default()
    };
    ui.add(
        Poster::new("game", "Game", picture)
            .badge("67%")
            .part(Some(0.67))
            .style(style),
    )
}

/// Areas and texture coordinates of the painted pictures.
fn pictures(output: &FullOutput) -> Vec<(Rect, Rect)> {
    let picture = |shape: &egui::epaint::ClippedShape| match &shape.shape {
        Shape::Rect(r) => r.brush.as_ref().map(|brush| (r.rect, brush.uv)),
        _ => None,
    };
    output.shapes.iter().filter_map(picture).collect()
}

#[test]
fn poster_keeps_proportions_and_crops_the_picture() {
    let ctx = window();
    let texture = texture(&ctx, [200, 100]);
    let mut area = Rect::NOTHING;
    let output = frame(&ctx, vec![], |ui| {
        area = poster(ui, Some(SizedTexture::from_handle(&texture))).rect;
    });
    assert_eq!(area.size(), vec2(COVER, 200.0));
    let [(place, uv)] = pictures(&output)[..] else {
        panic!("one picture is expected");
    };
    assert_eq!(place, area);
    // A wide picture loses its sides and keeps its height.
    assert_eq!((uv.top(), uv.bottom()), (0.0, 1.0));
    assert!((uv.width() - 0.375).abs() < 1e-4);
}

#[test]
fn broken_pictures_and_sizes_are_harmless() {
    let ctx = window();
    let texture = texture(&ctx, [4, 4]);
    let broken = SizedTexture::new(texture.id(), vec2(0.0, f32::NAN));
    for width in [0.0, 1.0, 40.0] {
        let output = frame(&ctx, vec![], |ui| {
            ui.set_max_width(width);
            poster(ui, Some(broken));
            ui.add(Banner::new("wide", "Game", Some(broken)));
            ui.add(
                ListItem::new("item", "Game")
                    .picture(Some(broken))
                    .note("67%"),
            );
            ui.add(Poster::new("nan", "", None).part(Some(f32::NAN)));
        });
        assert!(pictures(&output).is_empty());
    }
}

#[test]
fn poster_and_item_work_with_mouse_and_keyboard() {
    let ctx = window();
    let mut opened = [0, 0];
    let mut draw = |ui: &mut Ui| {
        opened[0] += usize::from(poster(ui, None).clicked());
        opened[1] += usize::from(ui.add(ListItem::new("item", "Game")).clicked());
    };
    frame(&ctx, vec![], &mut draw);
    frame(&ctx, click(50.0, 50.0), &mut draw);
    frame(&ctx, secondary_click(50.0, 50.0), &mut draw);
    frame(&ctx, key(Key::Tab), &mut draw);
    frame(&ctx, key(Key::Tab), &mut draw);
    frame(&ctx, key(Key::Enter), &mut draw);
    frame(&ctx, vec![], &mut draw);
    assert_eq!(opened, [1, 1]);
}

#[test]
fn filmstrip_chooses_a_picture_and_keeps_it_in_view() {
    let ctx = window();
    let texture = texture(&ctx, [160, 90]);
    let row = [Some(SizedTexture::from_handle(&texture)); 9];
    let mut chosen = 0;
    let mut draw = |ui: &mut Ui| {
        ui.set_max_width(300.0);
        ui.add(Filmstrip::new("shots", &row, &mut chosen).label("Shots"));
    };
    frame(&ctx, vec![], &mut draw);
    // Frames are 114 wide with gaps of 10, so this is the second one.
    frame(&ctx, click(180.0, 30.0), &mut draw);
    frame(&ctx, key(Key::ArrowLeft), &mut draw);
    (0..20).for_each(|_| drop(frame(&ctx, key(Key::ArrowRight), &mut draw)));
    let output = frame(&ctx, vec![], &mut draw);
    let right = pictures(&output).last().unwrap().0.right();
    assert!((right - 300.0).abs() < 0.1, "{right}");
    assert_eq!(chosen, 8);

    for width in [0.0, 1.0] {
        frame(&ctx, vec![], |ui| {
            ui.set_max_width(width);
            ui.add(Filmstrip::new("shots", &row, &mut usize::MAX.clone()));
            ui.add(Filmstrip::new("none", &[], &mut 5));
        });
    }
}

#[test]
fn menu_opens_on_a_secondary_click_and_reports_the_action() {
    const ACTIONS: [&str; 3] = ["Play", "Open", "Remove"];
    let ctx = window();
    let mut chosen = vec![];
    let mut draw = |ui: &mut Ui| {
        let owner = poster(ui, None);
        chosen.extend(Menu::new(&ACTIONS).show(ui, &owner));
    };
    frame(&ctx, vec![], &mut draw);
    frame(&ctx, click(50.0, 50.0), &mut draw);
    frame(&ctx, vec![], &mut draw);
    assert!(!egui::Popup::is_any_open(&ctx));
    frame(&ctx, secondary_click(50.0, 50.0), &mut draw);
    (0..2).for_each(|_| drop(frame(&ctx, vec![], &mut draw)));
    assert!(egui::Popup::is_any_open(&ctx));
    // The second row: padding 5 and one row of 37 above it.
    frame(&ctx, click(90.0, 50.0 + 5.0 + 37.0 + 18.0), &mut draw);
    frame(&ctx, vec![], &mut draw);
    assert!(!egui::Popup::is_any_open(&ctx));
    assert_eq!(chosen, [1]);
    assert_eq!(ctx.memory(|memory| memory.focused()), None);
}

#[test]
fn menu_works_from_the_keyboard() {
    let ctx = window();
    let mut chosen = vec![];
    let mut draw = |ui: &mut Ui| {
        let owner = poster(ui, None);
        chosen.extend(Menu::new(&["Play", "Open", "Remove"]).show(ui, &owner));
    };
    let shortcut = |pressed| Event::Key {
        key: Key::F10,
        physical_key: None,
        pressed,
        repeat: false,
        modifiers: Modifiers::SHIFT,
    };
    frame(&ctx, vec![], &mut draw);
    frame(&ctx, key(Key::Tab), &mut draw);
    frame(&ctx, vec![shortcut(true), shortcut(false)], &mut draw);
    (0..2).for_each(|_| drop(frame(&ctx, vec![], &mut draw)));
    for step in [Key::ArrowDown, Key::ArrowDown, Key::ArrowDown, Key::Enter] {
        frame(&ctx, key(step), &mut draw);
        frame(&ctx, vec![], &mut draw);
    }
    assert!(!egui::Popup::is_any_open(&ctx));
    assert_eq!(chosen, [2]);
}

#[test]
fn still_pictures_do_not_repaint() {
    let ctx = window();
    let texture = texture(&ctx, [30, 40]);
    let mut draw = |ui: &mut Ui| {
        let picture = Some(SizedTexture::from_handle(&texture));
        poster(ui, picture);
        ui.add(Banner::new("wide", "Game", picture));
        ui.add(
            ListItem::new("item", "Game")
                .picture(picture)
                .selected(true),
        );
    };
    (0..3).for_each(|_| drop(frame(&ctx, vec![], &mut draw)));
    let output = frame(&ctx, vec![], &mut draw);
    let delay = output.viewport_output[&egui::ViewportId::ROOT].repaint_delay;
    assert_eq!(delay, std::time::Duration::MAX);
}

/// Texts in painting order.
fn words(output: &FullOutput) -> Vec<&str> {
    let shapes = output.shapes.iter();
    shapes
        .filter_map(|shape| match &shape.shape {
            egui::Shape::Text(text) => Some(text.galley.text()),
            _ => None,
        })
        .filter(|words| !words.is_empty())
        .collect()
}

#[test]
fn banner_caption_stays_inside_and_gives_way_to_a_logo() {
    let ctx = window();
    let wide = texture(&ctx, [160, 90]);
    let logo = texture(&ctx, [100, 400]);
    let [wide, logo] = [&wide, &logo].map(|handle| Some(SizedTexture::from_handle(handle)));
    let mut area = Rect::NOTHING;
    let mut draw = |ui: &mut Ui, picture, logo| {
        let banner = Banner::new("wide", "Game", picture).caption("Studio");
        area = ui.add(banner.logo(logo)).rect;
    };

    let output = frame(&ctx, vec![], |ui| draw(ui, None, None));
    // Without a picture the title is not repeated in the middle.
    assert_eq!(words(&output), ["Studio", "Game"]);
    let output = frame(&ctx, vec![], |ui| draw(ui, wide, logo));
    assert_eq!(words(&output), ["Studio"]);
    let (place, _) = *pictures(&output).last().unwrap();
    assert!(area.contains_rect(place));
    // A tall logo keeps its proportions.
    assert!((place.height() / place.width() - 4.0).abs() < 1e-3);
}
