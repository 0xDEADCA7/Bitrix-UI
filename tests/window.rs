use bitrix_ui::*;
use egui::{
    Context, Event, Id, Key, Modifiers, PointerButton, RawInput, Shape, ViewportCommand,
    ViewportId, pos2, viewport::ResizeDirection,
};
use std::collections::HashSet;

/// A window of the size of Bitrix Shift, driven without a real display.
struct Window {
    ctx: Context,
    time: f64,
    maximized: bool,
    fullscreen: bool,
    resizable: bool,
    focused: Option<Id>,
    texts: Vec<f32>,
    /// Corner radius of the background and the number of outlines.
    shell: (u8, usize),
}
impl Window {
    fn new() -> Self {
        let mut window = Self {
            ctx: Context::default(),
            time: 0.,
            maximized: false,
            fullscreen: false,
            resizable: true,
            focused: None,
            texts: vec![],
            shell: (0, 0),
        };
        window.frame(vec![]);
        window
    }
    fn frame(&mut self, events: Vec<Event>) -> Vec<ViewportCommand> {
        self.time += 0.05;
        let mut input = RawInput {
            screen_rect: Some(rect(0., 0., W, H)),
            time: Some(self.time),
            events,
            ..Default::default()
        };
        let viewport = input.viewports.entry(ViewportId::ROOT).or_default();
        viewport.maximized = Some(self.maximized);
        viewport.fullscreen = Some(self.fullscreen);
        let resizable = self.resizable;
        let mut output = self.ctx.run_ui(input, |ui| {
            WindowFrame::new("Bitrix")
                .resizable(resizable)
                .show(ui, |_| {});
        });
        output.textures_delta.clear();
        self.focused = self.ctx.memory(|m| m.focused());
        self.texts = output
            .shapes
            .iter()
            .filter_map(|s| match &s.shape {
                Shape::Text(t) => Some(t.pos.x),
                _ => None,
            })
            .collect();
        let screen = rect(0., 0., W, H);
        let shells = output.shapes.iter().filter_map(|s| match &s.shape {
            Shape::Rect(r) if r.rect == screen => Some(r),
            _ => None,
        });
        let shells: Vec<_> = shells.collect();
        let outlines = shells.iter().filter(|r| r.stroke.width > 0.).count();
        self.shell = (shells[0].corner_radius.nw, outlines);
        output.viewport_output[&ViewportId::ROOT].commands.clone()
    }
    fn button(&mut self, x: f32, y: f32, pressed: bool) -> Vec<ViewportCommand> {
        let pos = pos2(x, y);
        self.frame(vec![
            Event::PointerMoved(pos),
            Event::PointerButton {
                pos,
                button: PointerButton::Primary,
                pressed,
                modifiers: Modifiers::NONE,
            },
        ])
    }
    fn click(&mut self, x: f32, y: f32) -> Vec<ViewportCommand> {
        let mut commands = self.button(x, y, true);
        commands.extend(self.button(x, y, false));
        commands
    }
}

// Buttons are 36 points wide and end 16 points before the edge, as in Bitrix Shift.
const CLOSE: f32 = W - 16. - 18.;
const MIDDLE: f32 = CLOSE - 36.;
const LEFT: f32 = MIDDLE - 36.;
const ROW: f32 = 28.;

#[test]
fn buttons_send_window_commands() {
    use ViewportCommand::*;
    let mut window = Window::new();
    assert_eq!(window.click(CLOSE, ROW), [Close]);
    assert_eq!(window.click(MIDDLE, ROW), [Maximized(true)]);
    assert_eq!(window.click(LEFT, ROW), [Minimized(true)]);
    window.maximized = true;
    assert_eq!(window.click(MIDDLE, ROW), [Maximized(false)]);
}

#[test]
fn title_moves_on_drag_and_toggles_on_double_click() {
    use ViewportCommand::*;
    let mut window = Window::new();
    assert!(window.click(200., ROW).is_empty());
    assert_eq!(window.click(200., ROW), [Maximized(true)]);
    window.time += 5.;
    window.button(200., ROW, true);
    let drag = window.frame(vec![Event::PointerMoved(pos2(230., 40.))]);
    assert_eq!(drag, [StartDrag]);
}

#[test]
fn every_edge_and_corner_resizes_until_maximized() {
    use ResizeDirection::*;
    let zones = [
        (North, W / 2., 1.),
        (South, W / 2., H - 1.),
        (West, 1., H / 2.),
        (East, W - 1., H / 2.),
        (NorthWest, 8., 8.),
        (NorthEast, W - 8., 8.),
        (SouthWest, 8., H - 8.),
        (SouthEast, W - 8., H - 8.),
    ];
    for (direction, x, y) in zones {
        let mut window = Window::new();
        let commands = window.button(x, y, true);
        assert_eq!(commands, [ViewportCommand::BeginResize(direction)]);
        let silence: [fn(&mut Window); 3] = [
            |window| window.maximized = true,
            |window| window.fullscreen = true,
            |window| window.resizable = false,
        ];
        for change in silence {
            let mut window = Window::new();
            change(&mut window);
            window.frame(vec![]);
            assert!(window.button(x, y, true).is_empty());
        }
    }
}

#[test]
fn corners_are_square_when_the_window_fills_the_screen() {
    let mut window = Window::new();
    assert_eq!(window.shell, (28, 1));
    for (maximized, fullscreen) in [(true, false), (false, true), (true, true)] {
        (window.maximized, window.fullscreen) = (maximized, fullscreen);
        window.frame(vec![]);
        assert_eq!(window.shell, (0, 0));
    }
}

#[test]
fn fullscreen_window_does_not_move() {
    let mut window = Window::new();
    window.fullscreen = true;
    window.frame(vec![]);
    assert!(window.click(200., ROW).is_empty());
    assert!(window.click(200., ROW).is_empty());
    window.time += 5.;
    window.button(200., ROW, true);
    let drag = window.frame(vec![Event::PointerMoved(pos2(230., 40.))]);
    assert!(drag.is_empty());
}

#[test]
fn fixed_window_has_only_minimize_and_close() {
    use ViewportCommand::*;
    let mut window = Window::new();
    window.resizable = false;
    window.frame(vec![]);
    assert_eq!(window.click(CLOSE, ROW), [Close]);
    assert_eq!(window.click(MIDDLE, ROW), [Minimized(true)]);
    assert!(window.click(LEFT, ROW).is_empty());
    assert!(window.click(LEFT, ROW).is_empty());
}

#[test]
fn title_starts_where_shift_places_its_first_tab() {
    assert_eq!(Window::new().texts, [66.]);
}

#[test]
fn tab_key_visits_only_the_three_buttons() {
    let mut window = Window::new();
    let mut stops = vec![];
    for _ in 0..6 {
        window.frame(vec![Event::Key {
            key: Key::Tab,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        }]);
        window.frame(vec![]);
        stops.push(window.focused);
    }
    assert!(stops.iter().all(Option::is_some));
    let unique: HashSet<_> = stops.into_iter().collect();
    assert_eq!(unique.len(), 3);
}

/// Draws two tabs in the header. Returns the texts, the commands and whether the tabs changed.
fn header(
    ctx: &Context,
    width: f32,
    events: Vec<Event>,
    page: &mut usize,
) -> (Vec<String>, Vec<ViewportCommand>, bool) {
    let input = RawInput {
        screen_rect: Some(rect(0., 0., width, H)),
        events,
        ..Default::default()
    };
    let mut is_changed = false;
    let mut output = ctx.run_ui(input, |ui| {
        let tabs = [Tab::new(0, "Library"), Tab::new(1, "Downloads").count(2)];
        WindowFrame::new("Bitrix").show_with_header(ui, |header, ui| {
            let bar = Tabs::new("pages", &tabs, page).variant(TabVariant::Plain);
            is_changed = header.add(bar).changed();
            assert_eq!(ui.max_rect().top(), 56.);
        });
    });
    output.textures_delta.clear();
    let texts = output.shapes.iter().filter_map(|shape| match &shape.shape {
        Shape::Text(text) => Some(text.galley.text().to_owned()),
        _ => None,
    });
    let commands = output.viewport_output[&ViewportId::ROOT].commands.clone();
    (texts.collect(), commands, is_changed)
}

fn press(x: f32, y: f32) -> [Vec<Event>; 2] {
    let pos = pos2(x, y);
    [true, false].map(|pressed| {
        vec![
            Event::PointerMoved(pos),
            Event::PointerButton {
                pos,
                button: PointerButton::Primary,
                pressed,
                modifiers: Modifiers::NONE,
            },
        ]
    })
}

#[test]
fn header_tabs_replace_the_title_and_do_not_move_the_window() {
    let ctx = Context::default();
    let mut page = 0;
    header(&ctx, W, vec![], &mut page);
    let (texts, ..) = header(&ctx, W, vec![], &mut page);
    assert_eq!(texts, ["Library", "Downloads  2"]);
    for events in press(150., ROW) {
        let (_, commands, _) = header(&ctx, W, events, &mut page);
        assert!(commands.is_empty());
    }
    assert_eq!(page, 1);
}

#[test]
fn header_tabs_fold_into_a_menu_without_room() {
    const NARROW: f32 = 300.;
    let ctx = Context::default();
    let mut page = 0;
    header(&ctx, NARROW, vec![], &mut page);
    let (texts, ..) = header(&ctx, NARROW, vec![], &mut page);
    assert_eq!(texts, ["Library"]);
    // The first click opens the list, the second one takes its last row.
    let mut changes = 0;
    for [down, up] in [press(80., ROW), press(120., 117.)] {
        for events in [down, up, vec![]] {
            changes += usize::from(header(&ctx, NARROW, events, &mut page).2);
        }
    }
    assert_eq!((page, changes), (1, 1));
}
