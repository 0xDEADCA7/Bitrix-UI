# Bitrix UI design system

A document for AI agents that build apps with this library or add components to it. The goal: every new screen looks like [Bitrix Shift](https://github.com/0xDEADCA7/Bitrix-Shift). Dark background, one light accent, large corner radii, no unnecessary lines.

All sizes are in logical pixels (egui points). At 100% scale one point equals one screen pixel. The values in the tables are compared with the code by the test [tests/design_system.rs](tests/design_system.rs), and the examples are compiled by `cargo test`. If the document and the code disagree, the code is right and the document must be fixed.

1. [Rules](#1-rules)
2. [Glossary](#2-glossary)
3. [Tokens](#3-tokens)
4. [Screen grid](#4-screen-grid)
5. [Text and icons](#5-text-and-icons)
6. [States](#6-states)
7. [Components](#7-components)
8. [Window frame](#8-window-frame)
9. [How to add a component](#9-how-to-add-a-component)
10. [Checklist before delivery](#10-checklist-before-delivery)

## 1. Rules

### Required

- Call `fonts(ctx)` once at startup. Without it, text is drawn in the wrong font.
- Use a ready component from [section 7](#7-components). If none fits, add one to the library by following [section 9](#9-how-to-add-a-component).
- Keep the default style. Sizes, colors, spacing and durations may only be changed within the "Allowed" column.
- Take colors from the theme: `Theme::current(ctx)` or `Tokens::current(ui)`.
- Take distances between components from tokens: `GAP` between screen blocks, `Tokens::gap` inside a group, `X` to the window edge.
- Get data (texts, numbers, lists, audio) from the app. A component shows it and reports changes.
- Give every component a stable key that does not depend on its label or language.
- Pass screen reader labels in the interface language wherever a component has `.label()` or `.labels()`.
- Have one main action per screen, `Kind::Main`. All other buttons are `Kind::Alt`.

### Forbidden

- Values outside the "Allowed" column, even if the component accepts them.
- Custom colors, gradients, shadows and outlines around cards. A block is set apart by the `SURFACE` fill, not by a border.
- Drawing a copy of a ready component by hand, including with standard egui widgets (`ui.button`, `ui.checkbox`, `ui.add(Slider)`).
- The error color `BAD` for anything other than an error.
- Emoji instead of icons, and fonts that are not in `Typeface`.
- Calling `request_repaint()` every frame. A repaint is only needed on input, new data or a running animation. Components request it themselves.
- Animation that `Motion::OFF` does not turn off.

### What you may choose freely

The layout: which components are on the screen, in what order and how wide. Use the Bitrix Shift screens and the [grid from section 4](#4-screen-grid) as a guide.

## 2. Glossary

| Term | Name in code | Meaning |
| --- | --- | --- |
| Token | constants, `Theme`, `Tokens`, `Metrics`, `Motion`, `Effects` | A named style value. Components read the name, not the number |
| Theme | `Theme` | Colors, font and animation speed of the whole app. Set with `Theme::install` |
| Group tokens | `Tokens` | Colors and sizes for a part of the window. `Tokens::scope` changes them only for nested components |
| Metrics | `Metrics` | Sizes of charts, controls and indicators. Set with `Metrics::install` |
| Accent | `Tokens::accent` | The most prominent color. Same as the text color by default |
| Surface | `Theme::surface` | Fill of a card, row or field |
| Raised layer | `Theme::raised` | Fill of an element that lies on a surface |
| State | hover, active, focus, disabled | Pointer over, pressed, keyboard focus, turned off |
| Focus ring | `focus` | Outline around the element selected with the keyboard |
| Key | first argument of `new` | A stable name by which egui remembers the state of a component |
| Local style | `WidgetStyle`, `ControlStyle`, `ButtonStyle` | A departure from the theme for one component |
| Rectangle API | functions with `Rect` | The component is drawn at the given coordinates |
| Flow API | `ui.add(...)` | The component takes its own place in the egui layout |
| Large square | `square()` | The main area of a Bitrix Shift screen, 392 × 392 |

## 3. Tokens

### Colors

| Token | Value | In the theme | Where to use |
| --- | --- | --- | --- |
| `BG` | `#0A0A0A` | `Theme::background` | Window background, text on a light fill |
| `SURFACE` | `#161616` | `Theme::surface` | Cards, rows, fields, secondary buttons |
| `RAISED` | `#262626` | `Theme::raised` | Elements on a card, tracks, a switch that is off, window outline |
| `TEXT` | `#F4F4F4` | `Theme::text` | Main text, accent, main button |
| `MUTED` | `#9A9A9A` | `Theme::muted` | Notes, inactive labels and icons |
| `BAD` | `#FF8A75` | `Theme::error` | Error text only |

Allowed: these six colors and blends between two of them with `lerp_to_gamma`.

### Window and grid

| Token | Value | Where to use |
| --- | --- | --- |
| `W` | 440 | Window width |
| `H` | 692 | Window height |
| `X` | 24 | Distance from the window edge to the content |
| `FULL` | 392 | Content width, `W - 2 * X` |
| `GAP` | 12 | Gap between screen blocks and between two buttons in a row |

### Group tokens

All flow API components read them.

| Token | Value | Allowed | Where to use |
| --- | --- | --- | --- |
| `Tokens::accent` | `TEXT` | theme color | Selected, filled, main |
| `Tokens::ink` | `TEXT` | theme color | Text |
| `Tokens::muted` | `MUTED` | theme color | Secondary text |
| `Tokens::surface` | `SURFACE` | theme color | Component fill |
| `Tokens::border` | `RAISED` | theme color | Tracks, dividers, empty part of a scale |
| `Tokens::background` | `BG` | theme color | Text on the accent, gaps |
| `Tokens::height` | 38 | 32–44 | Height of a field, button or row |
| `Tokens::gap` | 10 | 6–12 | Distance inside a group |
| `Tokens::radius` | 14 | 10–16 | Corner radius of a component |
| `Tokens::font_size` | 14 | 13–15 | Label size |

### Metrics

| Token | Value | Allowed | Where to use |
| --- | --- | --- | --- |
| `Metrics::chart` | 76 | 48–120 | Height of `Waveform`, `Spectrum` and `RateChart` |
| `Metrics::dial` | 88 | 56–120 | Side of `Knob` and `RingProgress` |
| `Metrics::stroke` | 2 | 1.5–3 | Thin lines: chart, pointer, cell outline |
| `Metrics::track` | 6 | 4–8 | Thickness of a track or ring |
| `Metrics::thumb` | 10 | 8–12 | Radius of the `RangeSlider` thumb |
| `Metrics::bar` | 3 | 2–4 | Width of a `Waveform` bar, smallest bar width in `Spectrum` and `RateChart` |
| `Metrics::bar_gap` | 3 | 2–4 | Gap between bars |
| `Metrics::cell` | 12 | 8–20 | Side of an `ActivityGrid` cell |
| `Metrics::cell_gap` | 3 | 2–4 | Gap between cells |
| `Metrics::cell_radius` | 3 | 2–4 | Corner radius of cells and bars |
| `Metrics::counter_size` | 32 | 20–44 | Digit size of `AnimatedCounter` |
| `Metrics::weight` | 600 | 500–600 | Weight of numbers and of the `HoldButton` label |
| `Metrics::peak_hold` | 0.65 | 0.3–1.5 | How many seconds `LevelMeter` holds the peak |
| `Metrics::shimmer` | 1.6 | 1.2–2.4 | Period of the `LoadingCard` shimmer, seconds |
| `Metrics::shimmer_width` | 0.32 | 0.2–0.5 | Half-width of the shimmer as a share of the card width |
| `Metrics::card_height` | 56 | 48–72 | Height of `LoadingCard` and `Stepper` |
| `Metrics::poster_ratio` | 0.75 | 0.6–1 | Width of `Poster` divided by its height |
| `Metrics::poster_radius` | 20 | 14–28 | Corner radius of `Poster` |
| `Metrics::banner` | 240 | 160–400, up to 720 for a large view of a shot | Height of `Banner` |
| `Metrics::banner_radius` | 28 | 20–36 | Corner radius of `Banner` |
| `Metrics::frame` | 64 | 48–88 | Height of a shot in `Filmstrip` |
| `Metrics::card_radius` | 28 | Do not change | Corner radius of `Card` and `DropZone` |
| `Metrics::card_padding` | 24 | 16–24 | Padding of `Card`, side padding of the text in `DropZone` |
| `Metrics::row` | 56 | 48–64 | Height of `Setting` without a note |
| `Metrics::tall_row` | 72 | 64–80 | Height of `Setting` with a note |
| `Metrics::drop_zone` | 108 | 96–160 | Height of `DropZone` |

### Animation

| Token | Value | Allowed | Where to use |
| --- | --- | --- | --- |
| `Motion::hover` | 0.12 | 0 or 0.08–0.2 | Hover response, seconds |
| `Motion::toggle` | 0.14 | 0 or 0.1–0.25 | Switches, tabs, checkmarks, seconds |
| `Motion::progress` | 0.25 | 0 or 0.15–0.4 | New data, appearance, progress, seconds |
| `Motion::pulse` | 2.4 | 0 or 1.2–3.6 | Pulse speed, radians per second |
| `Effects::hover` | Linear | any `Easing` | Hover curve |
| `Effects::toggle` | Linear | any `Easing` | Toggle curve |
| `Effects::progress` | Linear | any `Easing` | Progress curve |
| `Effects::focus_width` | 1.5 | 1.5–2.5 | Thickness of the focus ring |
| `Effects::focus_color` | None | `None` or `accent` | Ring color, `None` means the text color |
| `Effects::hover_mix` | 0.07 | 0.05–0.1 | How much lighter the fill gets on hover |
| `Effects::press_mix` | 0.14 | 0.1–0.18 | How much lighter the fill gets when pressed |
| `Effects::pulse_depth` | 1 | 0–1 | Pulse depth |

`Motion::OFF` turns off every animation in the app, including the menu fade-in and smooth scrolling of egui itself. A local duration cannot turn them back on. `Motion::default().speed(1.5)` speeds everything up at once, from 0.75 to 1.5 is allowed.

```rust
use bitrix_ui::*;

fn setup(ctx: &egui::Context, reduce_motion: bool) {
    fonts(ctx);
    Theme {
        motion: if reduce_motion { Motion::OFF } else { Motion::default() },
        ..Default::default()
    }
    .install(ctx);
}
```

## 4. Screen grid

A Bitrix Shift screen, window 440 × 692:

| Area | Rectangle (x, y, width, height) | Content |
| --- | --- | --- |
| Header | 0, 0, 440, 56 | Mark, title or tabs, window buttons |
| Large square | 24, 56, 392, 392 | The main thing on the screen: files, QR code, progress |
| Rows | 24, from 460 to 600, 392, 56 or 64 | Settings and input, `GAP` between them |
| Action | 24, 612, 392, 56 | Main button |
| Two actions | 24, 612, 190, 56 and 226, 612, 190, 56 | `Alt` on the left, `Main` on the right |

- All edges are aligned to `X` on the left and right. 24 remains below the button.
- Inside a row, text starts 20 from the left edge and a switch ends 20 from the right edge.
- Two lines of text: the main one 15/500 is 10 above the center, the note 14 `MUTED` is 11 below the center.
- Settings are collected in groups: a 20/600 heading, below it a [`Card`](#card-and-setting) with `Setting` rows: `SURFACE`, radius 28, rows of 72 (56 without a note), padding 24.
- In a window of another size, the margins and heights stay the same and the content takes the width.
- In a flow layout, set `ui.spacing_mut().item_spacing = vec2(t.gap, t.gap)`, where `t = Tokens::current(ui)`.

```rust
use bitrix_ui::*;
use egui::{Align2, Ui, vec2};

fn screen(ui: &mut Ui, secured: &mut bool) -> bool {
    waiting(ui, "Waiting for the recipient");
    let line = rect(X, square().bottom() + GAP, FULL, 56.0);
    row(ui, line);
    text("PIN code").weight(500.0).at(
        ui.painter(),
        line.left_center() + vec2(20.0, 0.0),
        Align2::LEFT_CENTER,
    );
    switch(ui, line.right_center() - vec2(20.0, 0.0), secured, "Protect with a PIN code");
    button(ui, rect(X, H - X - 56.0, FULL, 56.0), "Create link", Kind::Main)
}
```

## 5. Text and icons

`text(...)` by default: size 15, weight 400, theme color, one line, width 392, ellipsis at the end. The line height is 1.3 of the size. `.measure(painter)` returns the size of the text without drawing it, so that space for a long label can be reserved in advance.

| Role | Size | Weight | Color |
| --- | --- | --- | --- |
| Large number | 44 | 600 | `TEXT` |
| Screen title | 28 | 600 | `TEXT` |
| Title in the large square | 22 | 600 | `TEXT` |
| Section heading | 20 | 600 | `TEXT` |
| Main button | 16 | 600 | `BG` |
| Main text | 15 | 400 or 500 | `TEXT` |
| Note, component label | 14 | 400 or 500 | `MUTED` or `TEXT` |
| Label under an icon | 12 | 500 | `MUTED` or `TEXT` |

Allowed: only the sizes and weights from the table. The exceptions are already inside ready components: 13/550 in the `Table` header, 11 for the column number, 13 in the `EmptyState` note, 12.5 in the `Identity` note. Do not use them in your own screens. The typeface is `Typeface::Geist`, for code and addresses `Typeface::Mono`. The whole interface can be switched to `Manrope` or `Onest` with `Theme::family`.

Icons are drawn by `icon(painter, Icon::Check, center, size, color)` on a 24 × 24 grid. Allowed sizes: 14, 16, 20, 23, 28. The whole set is changed with `IconSet::install`: `Bitrix` (default), `Tabler`, `Phosphor`. Available icons: `P2p`, `Lan`, `Torrent`, `Tor`, `Ngrok`, `Plus`, `Close`, `Minimize`, `Settings`, `Copy`, `Check`, `Back`, `Image`, `Paste`, `Folder`, `People`, `Lock`.

`mark(painter, rect)` draws the Bitrix mark, its size in the header is 22 × 22. `app_icon(64)` returns the window icon.

## 6. States

| State | Look | How it turns on |
| --- | --- | --- |
| Normal | Fill and text from the component table | — |
| Hover | A dark fill gets lighter by `Effects::hover_mix`, a light one turns white, 0.12 s | The pointer is over the element |
| Pressed (active) | A dark fill gets lighter by `Effects::press_mix`, a light one turns `#D2D2D2` | The mouse button is held down |
| Focus | A 1.5 ring at a distance of 3 from the edge, its radius is larger by 3 | Tab, Shift+Tab |
| Disabled | The element fades and does not react to input | `ui.add_enabled(false, ...)`, `Control::enabled(false)`, `Kind::Off` |

Keyboard:

| Components | Keys |
| --- | --- |
| Buttons, switches, checkboxes | Space or Enter |
| `Tabs`, `choice` | ← → Home End |
| `Control::slider`, `Waveform`, `Knob`, `RangeSlider` | ← → by 1% or by one step, Home End to the start and the end |
| `ReorderList` | ↑ ↓ move the row |
| `HoldButton` | Hold Space or Enter |
| `dropdown` | ↑ ↓ Enter, Esc closes |
| `Filmstrip` | The left and right arrows select a shot |
| `DropZone` | Space or Enter opens the file picker |
| `Poster`, `ListItem` | Enter opens, Shift+F10 shows the menu if there is one |
| `Menu` | ↑ ↓ Enter, Esc closes |

## 7. Components

### Common parameters of the new components

Components from the sections "Audio and data", "Controls and actions" and "Process" accept `.style(WidgetStyle { .. })`:

| Parameter | Default | Allowed |
| --- | --- | --- |
| `WidgetStyle::tokens` | None | Group tokens within section 3 |
| `WidgetStyle::metrics` | None | Metrics within section 3 |
| `WidgetStyle::width` | None | Any layout width. `None` takes all the available width |
| `WidgetStyle::height` | None | Listed for each component |
| `WidgetStyle::duration` | None | 0 (no animation) or 0.1–0.4 s |
| `WidgetStyle::easing` | None | Any `Easing` |

`None` means the value from the theme. A zero duration turns off the transitions of one component and does not shorten working timers, such as the hold time of `HoldButton`.

```rust
use bitrix_ui::*;

fn calm(ui: &mut egui::Ui, part: f32) {
    let style = WidgetStyle {
        duration: Some(0.0),
        ..Default::default()
    };
    ui.add(RingProgress::new("upload", part).style(style));
}
```

### Buttons

#### button

A main or secondary action. Height above 50: radius 20, text 16. Lower: radius 17, text 15. Weight 600, text padding 8 on each side.

| Kind | Fill | Text | When |
| --- | --- | --- | --- |
| `Kind::Main` | `TEXT` | `BG` | The one main action of the screen |
| `Kind::Alt` | `SURFACE` | `TEXT` | Other actions |
| `Kind::Off` | `SURFACE` | `MUTED` | The action is not available yet, clicks are ignored |

The main button is at the bottom of the screen. The exception is an item screen with a `Banner` at the top: there it sits right under the banner on the left, and stays at the top edge while scrolling.

Allowed heights: 56 for a screen action, 36–44 inside a row. `styled_button` accepts a `ButtonStyle`, `button_with_id` also accepts a key (needed in repeated rows).

| Parameter | Default | Allowed |
| --- | --- | --- |
| `ButtonStyle::fill` | None | Theme color |
| `ButtonStyle::ink` | None | Theme color that contrasts with the fill |
| `ButtonStyle::radius` | None | 12–20 |
| `ButtonStyle::size` | None | 14–16 |
| `ButtonStyle::weight` | None | 500–600 |
| `ButtonStyle::family` | None | `Typeface::family()` |

```rust
use bitrix_ui::*;

fn actions(ui: &egui::Ui) -> (bool, bool) {
    let half = (FULL - GAP) / 2.0;
    let top = H - X - 56.0;
    let back = button(ui, rect(X, top, half, 56.0), "Back", Kind::Alt);
    let retry = button(ui, rect(X + half + GAP, top, half, 56.0), "Try again", Kind::Main);
    (back, retry)
}
```

#### icon_button

An action without a label. A tooltip on hover is required, this is the `label` argument. Icon 20. On the window background the radius is 12 and `RAISED` appears on hover. On a card the radius is 13 and the fill is `RAISED`. Allowed sizes: 36 × 36 in the header, 40 × 40 in a row, 38 × 38 next to `Favorite`, 52 × 52 in the large square. `icon_button_with_id` also accepts a key and returns a `Response` to which a `Menu` can be attached.

```rust
use bitrix_ui::*;

fn settings(ui: &egui::Ui) -> bool {
    icon_button(ui, rect(300.0, 10.0, 36.0, 36.0), Icon::Settings, "Settings", BG, MUTED)
}
```

#### HoldButton

Confirms a dangerous action: delete, stop, reset. Height 38, radius 14, text 14/600. While the button is held, the `accent` fill moves from left to right. It fires once, so check `.changed()`, not `.clicked()`. Moving the pointer off the button, releasing it or losing window focus cancels the hold. The right mouse button does not count.

Allowed: hold time 0.5–3 s, height 36–56.

```rust
use bitrix_ui::*;
use std::time::Duration;

fn delete(ui: &mut egui::Ui) -> bool {
    ui.add(HoldButton::new("delete", "Hold to delete", Duration::from_secs(1)))
        .changed()
}
```

### Selection

#### switch

Turns a setting on or off right away. Size 44 × 28, knob 20 × 20. Off: track `RAISED`, knob `MUTED`. On: track `TEXT`, knob `BG`. The anchor point is the middle of the right edge. `switch_in` draws in the given `Rect` and accepts a style.

| Parameter | Default | Allowed |
| --- | --- | --- |
| `SwitchStyle::padding` | 4 | 3–5 |
| `SwitchStyle::hit_padding` | 0 | 0–8, `switch` itself uses 8 |
| `SwitchStyle::radius` | 10 | 8–14 |
| `SwitchStyle::knob_radius` | 7 | `radius - 3` |
| `SwitchStyle::active` | None | Theme color |
| `SwitchStyle::inactive` | None | Theme color |
| `SwitchStyle::duration` | None | 0 or 0.1–0.25 |
| `SwitchStyle::easing` | None | Any `Easing` |

```rust
use bitrix_ui::*;

fn sound(ui: &egui::Ui, line: egui::Rect, on: &mut bool) -> bool {
    switch(ui, line.right_center() - egui::vec2(20.0, 0.0), on, "Sound")
}
```

#### choice

A choice between two equal options. Height 38, padding 3, outer radius 14, inner radius 11, text 14/500. The selected segment is `TEXT` with `BG` text. Each option is 56–140 wide.

```rust
use bitrix_ui::*;

fn units(ui: &egui::Ui, line: egui::Rect, bits: &mut bool) -> bool {
    let at = line.right_center() - egui::vec2(20.0, 0.0);
    choice(ui, at, bits, "Units", ["MB", "Mbit"], [72.0, 72.0])
}
```

#### Tabs

Switches between sections of one screen, from 2 to 5 tabs. The sizes are the same as for `choice`. The variant is `TabVariant::Segmented` (default) or `Underline` with a line 3 thick. `Tab::disabled()` turns a tab off, `Tab::count(n)` adds a number. `Tabs::manual(true)` changes the section only on Enter or Space.

The `TabVariant::Plain` variant is meant for the window header, as in Bitrix Shift: only words 15/500 with a gap of 20, the selected one in `TEXT`, the others in `MUTED`. If the words do not fit, they collapse into one button with an arrow, and the list of tabs opens under it. See the example in [section 8](#8-window-frame).

```rust
use bitrix_ui::*;

fn sections(ui: &mut egui::Ui, selected: &mut usize) {
    let tabs = [Tab::new(0, "Send"), Tab::new(1, "Receive")];
    ui.add(Tabs::new("sections", &tabs, selected));
}
```

#### dropdown

A choice of one option out of three or more. Button height 38–48, width from 140. Text 15/500 with a padding of 16. The open list is on `RAISED`, the selected item has a checkmark of 16. `show_with_chevron(..., true)` animates the arrow.

| Parameter | Default | Allowed |
| --- | --- | --- |
| `DropdownStyle::radius` | 15 | 12–17 |
| `DropdownStyle::popup_radius` | 17 | 14–20 |
| `DropdownStyle::item_radius` | 12 | `popup_radius - 5` |
| `DropdownStyle::row_height` | 37 | 34–42 |
| `DropdownStyle::max_rows` | 8 | 4–10 |
| `DropdownStyle::size` | 15 | 14–15 |
| `DropdownStyle::gap` | 4 | 4–8 |
| `DropdownStyle::fill` | None | Theme color |
| `DropdownStyle::popup_fill` | None | Theme color |

```rust
use bitrix_ui::*;

fn language(ui: &egui::Ui, selected: &mut usize) -> bool {
    let place = rect(X + FULL - 192.0, 68.0, 192.0, 42.0);
    dropdown(ui, "language", place, "Language", &["English", "Deutsch", "Français"], selected)
}
```

#### Control and Field

The same form elements in two forms. `Control::new(key, rect)` draws in the given rectangle, `Field::new(key)` takes its place in the flow: full width, height `Tokens::height`.

| Method | When | Sizes |
| --- | --- | --- |
| `checkbox` | An independent option | A square of 1.4 of the text size (21 at 15), checkmark inside |
| `radio` | One option out of 2–5, all visible | A circle with the same side, dot inside |
| `text_field`, in `Field` it is `input` | Entering a line or a password | Fill `SURFACE`, padding 10 |
| `slider` | One number from a range | Thumb up to 12, the track is half the thumb radius |
| `tabs` | Tabs by index | Same as `Tabs` |
| `badge` | A short status | Height 22–32, fill `RAISED`, weight 600 |
| `progress_bar` | A share from 0 to 1 | Height 4–10 |
| `spinner` | Waiting without a known share | Side 16–40 |
| `button` (only `Field`) | A button in the flow | Radius 14, text 14. With `.fit()` the width follows the label with a padding of 16 on each side: for a row of buttons in `ui.horizontal` |

| Parameter | Default | Allowed |
| --- | --- | --- |
| `ControlStyle::accent` | None | Theme color |
| `ControlStyle::fill` | None | Theme color |
| `ControlStyle::ink` | None | Theme color |
| `ControlStyle::radius` | 14 | 10–16 |
| `ControlStyle::size` | 15 | 13–15, 14 inside `Field` |
| `ControlStyle::gap` | 10 | 6–12 |
| `ControlStyle::duration` | None | 0 or 0.1–0.4 |
| `ControlStyle::easing` | None | Any `Easing` |

```rust
use bitrix_ui::*;

fn form(ui: &mut egui::Ui, name: &mut String, notify: &mut bool, speed: &mut f32) -> bool {
    ui.add(Field::new("name").input("Device name", name, false));
    ui.add(Field::new("notify").checkbox("Notify about downloads", notify));
    ui.add(Field::new("speed").slider("Speed", speed, 1.0..=100.0, 1.0));
    ui.add(Field::new("save").button("Save", Kind::Main)).clicked()
}

fn status(ui: &egui::Ui, part: f32) {
    Control::new("state", rect(X, 460.0, 96.0, 28.0)).badge(ui, "Online");
    Control::new("bar", rect(X, 500.0, FULL, 6.0)).progress_bar(ui, part);
    Control::new("wait", rect(X, 518.0, 24.0, 24.0)).spinner(ui);
}
```

#### Chip

A filter that can be on together with others. Height 30.4 (0.8 of `Tokens::height`), radius 11, text 14/500. On: `accent` and a checkmark of 15. The width follows the text or is set with `.width()`.

```rust
use bitrix_ui::*;

fn filter(ui: &mut egui::Ui, images: &mut bool) {
    ui.add(Chip::new("images", "Images", images));
}
```

#### Favorite

Marks an item as a favorite. Side 38, a star with a 1.4 outline. The color is changed with `.color()`, theme colors are allowed.

```rust
use bitrix_ui::*;

fn star(ui: &mut egui::Ui, id: u64, starred: &mut bool) {
    ui.add(Favorite::new(id, "Add to favorites", starred));
}
```

#### Search

Searches a list. Height 38, radius 14, a magnifier on the left, a clear button appears together with the text. Esc clears the field. The label of the clear button is passed with `.clear_label()`.

```rust
use bitrix_ui::*;

fn find(ui: &mut egui::Ui, query: &mut String) -> bool {
    ui.add(Search::new("find", query, "Name or role").clear_label("Clear"))
        .changed()
}
```

#### DropZone

A place for files, usually the first thing on the screen. Full width, height 108, radius 28, fill `SURFACE`. In the middle there is a plus of 23, a title 15/500 and a note 14 `MUTED`. While a file is held over the window, the fill changes to `RAISED`. On a click the app opens its own file picker.

The app reads dropped files itself, from any place in the window. When files are selected, change the title and the note, not the height: the screen must not jump. The title fits on one line, the note takes no more than two.

```rust
use bitrix_ui::*;
use std::path::PathBuf;

/// The second value: clicked, time to open the file picker.
fn files(ui: &mut egui::Ui) -> (Vec<PathBuf>, bool) {
    let zone = DropZone::new("files", "Drop a video here").note("or click to choose one");
    let is_clicked = ui.add(zone).clicked();
    let dropped = ui.input(|input| input.raw.dropped_files.clone());
    (dropped.iter().map(|file| file.path().to_owned()).collect(), is_clicked)
}
```

### Controls and actions

#### Knob

Volume, gain, balance: a value that is convenient to turn. Side 88, a 270° arc 6 thick, an inner circle with a radius of 33 on `SURFACE`, a pointer line 2 thick. There is a 90° dead zone at the bottom: when dragged, the value stops at the limit and does not jump to the other end. Allowed side 56–120. Screen reader label: `.label()`.

```rust
use bitrix_ui::*;

fn volume(ui: &mut egui::Ui, value: &mut f32) -> bool {
    ui.add(Knob::new("volume", value, 0.0..=1.0).label("Volume")).changed()
}
```

#### RangeSlider

A span: the start and end of a clip, a price from and to. Height 38, track 6, thumbs with a radius of 10 and a gap of 2. The ends cannot swap places. The range must be ascending. Screen reader labels: `.labels(min, max)`. Allowed height 32–44.

```rust
use bitrix_ui::*;

fn trim(ui: &mut egui::Ui, part: &mut [f32; 2]) {
    ui.add(RangeSlider::new("trim", part, 0.0..=1.0).labels("Start", "End"));
}
```

#### ReorderList

The order of a queue or priorities. Row 38, radius 14, gap 10, a handle of two lines on the left, text with a padding of 40. The grabbed row follows the pointer above the others, and its neighbors make room in 0.25 s. The order in the data changes on release, check `.changed()`. If another row takes the place of the grabbed one, the drag is cancelled. Items are `T: AsRef<str>`. Allowed row height 36–56, up to 12 rows.

```rust
use bitrix_ui::*;

fn queue(ui: &mut egui::Ui, files: &mut [String]) -> bool {
    ui.add(ReorderList::new("queue", files)).changed()
}
```

### Audio and data

The name of a chart for a screen reader is set with `.label()`. `Spectrum`, `Sparkline` and `ActivityGrid` have no text value, so write the main number next to them.

#### Waveform

An audio file track made of vertical bars, with seeking. Height 76, bar 3, gap 3, radius 3. The played part is `accent`, the rest is `border`. The app passes samples from −1 to 1 and a position from 0 to 1. If there are more samples than bars, the peak of each part is shown. If there are fewer, samples are repeated, and the track still consists of thin bars. Screen reader label: `.label()`. Allowed height 48–120.

```rust
use bitrix_ui::*;

fn player(ui: &mut egui::Ui, samples: &[f32], position: &mut f32) -> bool {
    ui.add(Waveform::new("track", samples, position).label("Position")).changed()
}
```

#### Spectrum

Loudness by frequency in real time. Height 76, gap 3, a bar is at least 3 wide and at least 2 high. The higher the level from 0 to 1, the closer the color is to `accent`. Display only. Allowed: 16–64 bars, height 48–120.

```rust
use bitrix_ui::*;

fn bands(ui: &mut egui::Ui, levels: &[f32]) {
    ui.add(Spectrum::new("bands", levels).label("Loudness by frequency"));
}
```

#### LevelMeter

Microphone or volume level. Area 38, scale 6, peak mark 2 × 16. The peak is held for 0.65 s and then returns to the current level, `.peak_hold()` changes the time within 0.3–1.5 s. Allowed area height 16–44.

```rust
use bitrix_ui::*;

fn microphone(ui: &mut egui::Ui, level: f32) {
    ui.add(LevelMeter::new("microphone", level));
}
```

#### ActivityGrid

Activity by day, as on GitHub. Cell 12, gap 3, radius 3. It appears from left to right column by column, and on new data the cells change color smoothly. On hover a cell gets an outline of 2 and a tooltip. Values go by column: first the whole first column from top to bottom.

| Parameter | Default | Allowed |
| --- | --- | --- |
| `rows`, `cols` | set by the app | Any, as long as the grid fits. 26 columns fit in 392 |
| `.cell_size()` | `Metrics::cell` | 8–20 |
| `.gap()` | `Metrics::cell_gap` | 2–4 |
| `.colors()` | 5 shades from `surface` to `accent` | 2–7 shades between theme colors, the first one is for zero |
| `.labels()` | number and level | A tooltip for each cell in the interface language |

```rust
use bitrix_ui::*;

fn year(ui: &mut egui::Ui, days: &[usize], tips: &[&str]) {
    ui.add(ActivityGrid::new("year", days, 7, 26).label("Activity over six months").labels(tips));
}
```

#### Sparkline

The course of one value next to a number, without axes. Height 38, line 2, a dot with a radius of 2 on the last value. It is scaled to its own minimum and maximum. When first shown, the line is drawn in 0.25 s. Allowed height 24–76, from 2 to 200 values.

```rust
use bitrix_ui::*;

fn trend(ui: &mut egui::Ui, speed: &[f32]) {
    ui.add(Sparkline::new("speed", speed).label("Speed"));
}
```

#### RateChart

Two rates over the last moments: the main one as `accent` bars, the second one as a `MUTED` line over them. For example, network and disk during a download. Height 76, gap 3, a bar is at least 3 wide, radius 3, line 2. The scale is shared and starts at zero, so the bars and the line can be compared. New values appear on the right, and the places of moments that have not passed yet are marked with `border` dots. The app passes ready values in the same units and puts their names and numbers next to the chart. Screen reader label: `.label()`. Allowed: 20–120 places (`.slots()`, 60 by default), height 48–120.

```rust
use bitrix_ui::*;

fn load(ui: &mut egui::Ui, network: &[f32], disk: &[f32]) {
    ui.add(RateChart::new("load", network).line(disk).label("Network and disk"));
}
```

#### RingProgress

A known share in a small space. Side 88, ring 6, percentage 14/600 in the center. For the main process on the screen use `progress`. Allowed side 56–120.

```rust
use bitrix_ui::*;

fn storage(ui: &mut egui::Ui, used: f32) {
    ui.add(RingProgress::new("storage", used));
}
```

#### AnimatedCounter

A number that changes before your eyes: files, bytes, points. Digits 32/600, area 42. Only the digits that changed roll. It accepts `u64`, write the units next to it. Allowed digit size 20–44 with `Metrics::counter_size`.

```rust
use bitrix_ui::*;

fn total(ui: &mut egui::Ui, files: u64) {
    ui.add(AnimatedCounter::new("total", files));
}
```

### Process

#### progress, waiting, done, failed

Four states of one transfer in the large square of 392 × 392. Swap them in the same place, do not show them together.

| Function | Look |
| --- | --- |
| `progress(ui, part)` | A 12 × 12 mosaic, gap 2, tile radius 7, outer corner 28, percentage 120/600 |
| `waiting(ui, label)` | A `SURFACE` square with a radius of 36, a light mark of 84–104 "breathes" inside, label 22/600 |
| `done(ui, label)` | A `TEXT` square, checkmark 112, label 22/600 in `BG` |
| `failed(ui, title, message)` | A `SURFACE` square, title 28/600, reason 15 in `BAD` |

The variants with `_in` accept a rectangle and scale everything down in proportion. Allowed side 200–392.

```rust
use bitrix_ui::*;

fn transfer(ui: &egui::Ui, part: Option<f32>, error: Option<&str>) {
    match (error, part) {
        (Some(reason), _) => failed(ui, "Something went wrong", reason),
        (None, None) => waiting(ui, "Connecting"),
        (None, Some(part)) if part >= 1.0 => done(ui, "Files sent"),
        (None, Some(part)) => progress(ui, part),
    }
}
```

#### TileProgress

The progress of one task in a row: on a card, in a queue, under a file name. Tiles of 12 × 12 with a gap of 3 and a radius of 3 take the full width. The finished part is `accent`, the rest is `border`. The edge tile gets lighter gradually, so fractions of a percent are visible too. When the share is unknown, pass `None`: a wave runs over the tiles. With `Motion::OFF` it stands still.

The app writes the percentage and the task name above the tiles, `.label()` gives the name to a screen reader. For the main transfer on the screen use `progress`, for a thin bar use `Control::progress_bar`. Allowed height 8–16.

```rust
use bitrix_ui::*;

fn task(ui: &mut egui::Ui, part: Option<f32>) {
    ui.add(TileProgress::new("task", part).label("Video download"));
}
```

#### Stepper

Where the user is in a process of several steps. Height 56, a circle with a radius of 14, line 2, label 14. A finished step has a checkmark. The app sets the step, counting from zero. To mark all steps as finished, pass their count. Allowed: 2–5 steps with one-word labels, height 48–72.

```rust
use bitrix_ui::*;

fn stage(ui: &mut egui::Ui, current: usize) {
    ui.add(Stepper::new("stage", &["Select", "Transfer", "Done"], current));
}
```

#### Skeleton and LoadingCard

A placeholder for content that takes longer than 0.3 s to load. `Skeleton::new(height)` is one pulsing plate with a radius of 14, use it to repeat the shape of the future content. `LoadingCard` is a ready list row with a height of 56: a portrait of 38 and two lines of 10, with a shimmer passing over them. Allowed height: `Skeleton` 10–392, `LoadingCard` 48–72.

```rust
use bitrix_ui::*;

fn loading(ui: &mut egui::Ui) {
    ui.add(Skeleton::new(76.0));
    ui.add(LoadingCard::new());
}
```

#### ToastStack

A short message about a successful action. Plate 38, radius 14, checkmark 14, text 14. The app stores the queue, and the time of each message runs separately from its first appearance. Do not show errors here, they must stay on the screen. Allowed time 2–10 s, no more than three messages on the screen.

```rust
use bitrix_ui::*;
use std::time::Duration;

fn copied(ui: &mut egui::Ui, toasts: &mut ToastStack, clicked: bool) {
    if clicked {
        toasts.push("Link copied", Duration::from_secs(3));
    }
    toasts.show(ui);
}
```

### Lists and people

#### row

The background of a settings row: `SURFACE`, radius 20. Height 56 for one line of text, 64 or 72 for two. See the example in [section 4](#4-screen-grid).

#### Card and Setting

`Card` is a screen block on `SURFACE`: full width, radius 28, padding 24. Inside it `Tokens::surface` becomes `RAISED` and `Tokens::border` gets even lighter, so no component blends into the card, neither a flow one nor one with a `Rect`. There is no need to pass a fill. Do not put a card inside a card. `.style(WidgetStyle)` changes the width and the tokens, the height in it is the smallest one.

`Setting` is a settings row: a title 15/500, below it a note 14 `MUTED` of up to two lines. Height 56, with a note 72. `.control(width)` leaves space for an element on the right, `show` returns this space with a height of 38. For `switch` and `choice` take its `right_center()`. Put the rows in `Card::new().rows()`: such a card has no padding at the top and bottom and no gaps. There are no divider lines between rows.

Allowed element width 40–200, but no more than half of the row.

```rust
use bitrix_ui::*;

fn settings(ui: &mut egui::Ui, language: &mut usize, subtitles: &mut bool) {
    Card::new().rows().show(ui, |ui| {
        let place = Setting::new("Language").control(148.0).show(ui);
        dropdown(ui, "language", place, "Language", &["English", "Deutsch"], language);

        let row = Setting::new("Subtitles").note("The file will appear next to the video");
        let place = row.control(44.0).show(ui);
        switch(ui, place.right_center(), subtitles, "Subtitles");
    });
}
```

#### Avatar and AvatarGroup

A portrait of a person or device: a picture, a drawing `.illustration(seed)` or initials. Side 40, radius 0.37 of the side. `.presence()` adds a status dot. Group: side 34, overlap 0.12, no more than 5 including the counter.

| Parameter | Default | Allowed |
| --- | --- | --- |
| `Avatar::size` | 40 | 24–96 |
| `Avatar::radius` | None | Do not change |
| `Avatar::colors` | None | Theme colors |
| `AvatarGroup::size` | 34 | 24–48 |
| `AvatarGroup::overlap` | 0.12 | 0–0.3 |
| `AvatarGroup::limit` | 5 | 3–7 |

Colorful portraits are turned on with `DetailPalette::Colorful.install(ctx)`. This is decided by the user, not by the agent.

```rust
use bitrix_ui::*;

fn team(ui: &mut egui::Ui) {
    let people = [Avatar::new("Anna Kim").presence(Presence::Online), Avatar::new("Leo Orlov")];
    ui.add(AvatarGroup::new(&people));
}
```

#### Identity

A portrait, a name and a note in one row. Height 56, portrait 39.2, name 14/600, note 12.5. Allowed height 44–72.

```rust
use bitrix_ui::*;

fn person(ui: &mut egui::Ui, name: &str, role: &str) {
    ui.add(Identity::new(Avatar::new(name), role));
}
```

#### EmptyState

An empty list or a search without results. Height 152, an icon of 23 in a circle with a radius of 22, title 16/600, note 13. Write what to do next. Allowed height 140–220.

```rust
use bitrix_ui::*;

fn empty(ui: &mut egui::Ui) {
    ui.add(EmptyState::new("Nothing here yet", "Drop files into the window").icon(Icon::Folder));
}
```

#### Table, SortHeader, Pagination, VirtualList

Records with several fields. Table height 320, rows 44, header 38. `Sort` stores the sorting, `Page` stores the page. A row is highlighted with the `SURFACE` fill on hover. `Pagination`: height 38, buttons 32.3. `VirtualList` draws only the visible rows, it is needed for 50 or more records. Allowed row height 36–56.

```rust
use bitrix_ui::*;
use egui::Align2;

fn files(ui: &mut egui::Ui, rows: &[(u64, String)], sort: &mut Sort<u8>, page: &mut Page) {
    let columns = [Column::new(0, "Name")];
    let table = Table::new("files", &columns).height(220.0);
    table.header(ui, sort);
    table.body(ui, page.slice(rows), |row| row.0, |ui, _, row| {
        text(&row.1).size(14.0).at(ui.painter(), ui.max_rect().left_center(), Align2::LEFT_CENTER);
    });
    ui.add(Pagination::new("pages", page, rows.len()).labels("Previous", "Next"));
}
```

#### scroll_style

A thin scroll bar: 6 on hover, 4 at rest. Call it inside a scroll area in the rectangle API. The function sets `item_spacing` to zero.

### Catalog

For libraries with pictures: games, movies, albums. The app loads the pictures and passes them as `SizedTexture`. While there is no picture, pass `None`: the space is kept, and the ready picture fades in over 0.25 s.

#### Poster

The cover of an item, a click opens it. Proportions 3 : 4, radius 20. The excess at the edges is cropped, the picture is not stretched. Without a picture: fill `SURFACE` and the title 14/600 in `MUTED`, up to three lines. On hover the picture gets lighter.

| Method | Look | When |
| --- | --- | --- |
| `.badge(words)` | A badge of 22 on `BG` in the bottom left corner, text 12/500 | A state in one or two words |
| `.part(share)` | A bar of 6 along the bottom edge with a margin of 10 | The item is downloading |
| `.faded(true)` | The picture with an opacity of 0.45 | The item cannot be opened yet |

Allowed width 120–240.

```rust
use bitrix_ui::*;
use egui::load::SizedTexture;

fn album(ui: &mut egui::Ui, id: u64, cover: Option<SizedTexture>) -> bool {
    let style = WidgetStyle { width: Some(156.0), ..Default::default() };
    ui.add(Poster::new(id, "Pacific Ocean", cover).badge("New").style(style)).clicked()
}
```

#### Banner

A wide picture at the top of an item screen. Takes the full width, height 240, radius 28. Display only.

`.caption(note)` writes the title and a note in the bottom left corner over the picture. The bottom two thirds of the picture darken towards the edge with `BG`, so the text is readable on any picture. Padding 24. The title is in `TEXT` with a weight of 600: size 28, in a banner wider than 560 it is 44. The note is 14 in `MUTED`. `.logo(texture)` replaces the title with a logo on a transparent background, no wider than 320 and no taller than half of the banner. Without `.caption`, do not write the title over the picture.

```rust
use bitrix_ui::*;
use egui::load::SizedTexture;

fn heading(ui: &mut egui::Ui, wide: Option<SizedTexture>) {
    ui.add(Banner::new("album", "Pacific Ocean", wide).caption("Shore Studio"));
}
```

#### Filmstrip

A strip of shots under a large picture. A click selects what to show above. Height 64, 16:9 shots with a radius of 14 and a gap of 10. The selected shot is outlined with a `TEXT` line 2 thick, the others are dimmed. A long strip moves by itself so that the selected shot is in the middle.

```rust
use bitrix_ui::*;
use egui::load::SizedTexture;

fn shots(ui: &mut egui::Ui, pictures: &[Option<SizedTexture>], current: &mut usize) {
    let picture = pictures.get(*current).copied().flatten();
    ui.add(Banner::new("shot", "Shot", picture));
    ui.add(Filmstrip::new("shots", pictures, current).label("Shots"));
}
```

#### ListItem

A row of a side list, a click selects the item. Height 38, radius 14, title 14/500, a picture of 26 with a radius of 8, a `MUTED` note on the right. The selected row is on `RAISED`, the others blend into the window background and appear on hover. `.faded(true)` dims the item. Allowed height 32–44, width from 200.

```rust
use bitrix_ui::*;

fn albums(ui: &mut egui::Ui, names: &[&str], current: &mut usize) {
    for (index, name) in names.iter().enumerate() {
        let item = ListItem::new(index, name).selected(index == *current);
        if ui.add(item).clicked() {
            *current = index;
        }
    }
}
```

#### Menu

Actions with one item. It opens at the pointer with the right mouse button or Shift+F10, and with `.on_click()` under a button on a normal click. It looks like the open list of `dropdown`: `RAISED`, radius 17, rows of 37. Pass only the actions that are available now, up to 8. Do not run a dangerous action right from the menu, open a screen with a `HoldButton` instead. Allowed width 180–280, the row style is set by `DropdownStyle`.

```rust
use bitrix_ui::*;

fn actions(ui: &egui::Ui, owner: &egui::Response) -> Option<usize> {
    Menu::new(&["Listen", "Open folder"]).show(ui, owner)
}
```

### Code and access

#### PinPad, PinInput, NumericKeypad

Entering a short code. `PinPad` is a ready screen of 392 × 617: title 28/600, note 15, six cells with a height of 58, a gap of 80, a keypad. `PinInput` and `NumericKeypad` are used separately. `pin_cells` only shows the code. The app checks and stores the code, the error text is passed with `.error()`, labels with `PinLabels`. Colors are taken from `Tokens`, so the keys are visible on a `Card` without any setup.

| Parameter | Default | Allowed |
| --- | --- | --- |
| `PinStyle::count` | 6 | 4–8 |
| `PinStyle::gap` | 8 | 6–10 |
| `PinStyle::radius` | 18 | 14–20 |
| `PinStyle::size` | 24 | 20–28 |
| `PinStyle::mask` | None | `None` or `Some('•')` |
| `KeypadStyle::row_height` | 86 | 64–86 |
| `KeypadStyle::gap` | 12 | 8–12 |
| `KeypadStyle::radius` | 24 | 18–24 |
| `KeypadStyle::digit_size` | 28 | 24–28 |
| `KeypadStyle::digit_weight` | 500 | 500–600 |
| `KeypadStyle::icon_size` | 28 | 24–28 |

```rust
use bitrix_ui::*;

fn unlock(ui: &mut egui::Ui, code: &mut String, error: Option<&str>) -> bool {
    PinPad::new("unlock", code).error(error).show(ui).completed
}
```

#### Qr

A link for a phone. A plate of 392 with a radius of 36, code 312. Do not change the colors and the shape: whether a camera can read the code depends on the contrast. Allowed side 280–392. Keep `Qr` in the app and create it again only for a new link.

```rust
use bitrix_ui::*;

fn share(ui: &egui::Ui, cached: &mut Option<Qr>, link: &str) {
    if !cached.as_ref().is_some_and(|code| code.is_for(link)) {
        *cached = Qr::new(link);
    }
    if let Some(code) = cached {
        code.paint(ui.painter(), square());
    }
}
```

## 8. Window frame

`WindowFrame` replaces the system title bar on Windows and Linux (X11 and Wayland). It is turned on explicitly, without it the window stays a normal one. The look is taken from Bitrix Shift: radius 28, an outline of 1 in `RAISED`, a header of 56 with the mark and the title, and the buttons "Minimize", "Maximize" and "Close" on the right.

| Action | Result |
| --- | --- |
| Drag the header | The window moves |
| Pull an edge or a corner | The window is resized |
| Double-click the header | Maximize or restore, without full-screen mode |
| Move the window to the screen edge | The system snaps it, the frame does not interfere |

A maximized or full-screen window has no corner radius, outline or resize zones. A full-screen window cannot be moved by the header. `.resizable(false)` removes the "Maximize" button and the zones at the edges, as in Bitrix Shift itself. In that case, turn off resizing in `ViewportBuilder` too. The button labels are in English by default, change them with `.labels([...])`: minimize, maximize, restore, close.

`show_with_header(ui, |header, ui| ...)` gives the app the space in the header between the mark and the window buttons instead of the title. This is the place for `TabVariant::Plain` tabs, and an `icon_button` of 36 × 36, such as "Settings", can stand at the right edge. Empty places in the header still move the window.

Requirements: `WindowFrame::viewport(...)` when the window is created, `WindowFrame::remove_shadow(...)` at startup on Windows, a transparent `clear_color`, `show` called once on the root `Ui`, a minimum window size of at least 440 × 392.

| Parameter | Default | Allowed |
| --- | --- | --- |
| `FrameStyle::radius` | 28 | Do not change |
| `FrameStyle::border` | 1 | Do not change |
| `FrameStyle::padding` | 24 | Do not change, this is `X` |
| `FrameStyle::header` | 56 | Do not change |
| `FrameStyle::mark` | 22 | Do not change |
| `FrameStyle::title_gap` | 20 | 12–20 |
| `FrameStyle::title_size` | 15 | 14–15 |
| `FrameStyle::weight` | 500 | 500–600 |
| `FrameStyle::button` | 36 | Do not change |
| `FrameStyle::button_radius` | 12 | Do not change |
| `FrameStyle::right` | 16 | Do not change |
| `FrameStyle::glyph` | 11 | 10–12 |
| `FrameStyle::glyph_stroke` | 1.5 | 1.5–2 |
| `FrameStyle::glyph_radius` | 2 | 1–3 |
| `FrameStyle::offset` | 3 | 2–3 |
| `FrameStyle::edge` | 6 | 4–8 |
| `FrameStyle::corner` | 16 | 12–20 |

```rust
use bitrix_ui::*;
use egui::{Ui, ViewportBuilder};

fn window() -> ViewportBuilder {
    WindowFrame::viewport(
        ViewportBuilder::default()
            .with_inner_size([W, H])
            .with_min_inner_size([W, FULL])
            .with_icon(app_icon(64)),
    )
}

// In the same place as `fonts`. The Windows shadow is square and shows behind the rounded corners.
fn setup(cc: &eframe::CreationContext) {
    fonts(&cc.egui_ctx);
    #[cfg(windows)]
    if let Some(window) = cc.winit_window() {
        WindowFrame::remove_shadow(window);
    }
}

// Inside eframe::App::ui. Also return [0.0; 4] from eframe::App::clear_color.
fn root(ui: &mut Ui) {
    WindowFrame::new("My app").show(ui, |ui| {
        ui.add(Field::new("start").button("Start", Kind::Main));
    });
}
```

Tabs in the header:

```rust
use bitrix_ui::*;
use egui::Ui;

fn root(ui: &mut Ui, page: &mut usize) {
    let tabs = [Tab::new(0, "Library"), Tab::new(1, "Downloads").count(2)];
    WindowFrame::new("My app").show_with_header(ui, |header, ui| {
        header.add(Tabs::new("pages", &tabs, page).variant(TabVariant::Plain));
        text("Content").at(ui.painter(), ui.max_rect().min, egui::Align2::LEFT_TOP);
    });
}
```

## 9. How to add a component

1. Make sure that no ready component or combination of them solves the task.
2. Create a struct in a suitable file in `src/widgets/`: `new(key, data)`, `.style(WidgetStyle)`, `impl Widget`. Pass data by reference, do not copy the app state.
3. Get the style in one line, `let s = self.style.resolve(ui)`. Then use `s.t` (tokens), `s.m` (metrics), `s.animate(...)`, `s.feedback(...)`.
4. If the value you need does not exist, add a field to `Metrics` with a meaningful name. Do not add fields to the public `Theme`, `Motion` and `Tokens`: apps that create them in full will break. Unnamed numbers in component code are forbidden, except for the coordinates of a drawing on its own grid: icons, portraits, transfer screens.
5. Handle hover, press, focus and the disabled state. Only the primary mouse button changes a value. Use `drag`, `pointer` and `adjust` from `src/widgets/visual.rs`. The `focus` ring, the `chevron` arrow and the waiting rhythm `Pulse` are in `src/paint.rs`, do not write your own.
6. Describe the component for a screen reader with `widget_info`. The app passes the name, the fallback name is written in English.
7. Request a repaint only during an animation or for the moment when a timer fires. With `Motion::OFF`, show the final state right away.
8. Check the edge cases: empty data, `NaN`, zero width, values out of range.
9. Add a behavior test to `tests/`, an example to `examples/demo/gallery.rs` and a section to this document: sizes, states, when to use it, an example, allowed values.

```rust
use bitrix_ui::*;
use egui::{Response, Sense, Ui, Widget, vec2};

/// A status dot. An app's own component made from the library tokens.
struct Dot {
    online: bool,
}

impl Widget for Dot {
    fn ui(self, ui: &mut Ui) -> Response {
        let t = Tokens::current(ui);
        let (area, response) = ui.allocate_exact_size(vec2(t.gap, t.gap), Sense::hover());
        let color = if self.online { t.accent } else { t.border };
        ui.painter().circle_filled(area.center(), t.gap / 2.0, color);
        response
    }
}
```

## 10. Checklist before delivery

An app screen:

- [ ] `fonts(ctx)` is called once at startup
- [ ] The code has no `Color32::from_rgb` or other custom colors
- [ ] All changed style parameters are within the "Allowed" column
- [ ] Spacing is taken from `X`, `GAP` and `Tokens::gap`
- [ ] There is one main button, it is at the bottom (under the `Banner` on an item screen), height 56
- [ ] One-line texts are not cut off in a window 440 wide in every interface language
- [ ] The screen can be used with the keyboard alone, and the focus ring is visible
- [ ] With `Motion::OFF` the screen works and nothing moves
- [ ] At rest the app does not repaint
- [ ] Next to a Bitrix Shift screen, the new screen looks like a part of the same program

A change in the library, in addition:

- [ ] `cargo fmt --check`
- [ ] `cargo build --locked --all-targets`
- [ ] `cargo clippy --locked --all-targets -- -D warnings`
- [ ] `cargo test --locked`
- [ ] The component is in `cargo run --example demo` and in the screenshot from `cargo run --example demo -- --capture`
- [ ] The screenshots of old components in `docs/screenshots/after` match `before`
- [ ] The tables in this document are updated
