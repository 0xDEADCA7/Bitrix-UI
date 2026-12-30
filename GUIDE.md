# Integrating Bitrix UI

[Overview](README.md) · [Design system, in Russian](DESIGN_SYSTEM.md) · [Architecture](ARCHITECTURE.md) · [Contributing](CONTRIBUTING.md)

## 1. Add the crate

Run these commands in the consuming Rust project.

```sh
cargo add egui@0.38.1
cargo add --path ../Bitrix-UI
```

Adjust the path to your checkout. The published v0.1.0 tag predates these additions.

If the app uses eframe, choose eframe 0.38 and check `cargo tree -d` for conflicting egui versions. The host provides a window and calls widget functions each frame.

## 2. Configure typography and colors

For the original Bitrix look, call `bitrix_ui::fonts(ctx)` once during startup. This installs the default egui fonts with Geist first in the proportional family. The default theme is available automatically.

### One theme per egui context

```rust
use bitrix_ui::{ButtonStyle, Kind, Theme, rect, styled_button};
use egui::{Color32, FontFamily};

fn setup(ctx: &egui::Context) {
    let mut theme = Theme::default();
    theme.family = FontFamily::Monospace;
    theme.primary.fill = Some(Color32::from_rgb(44, 80, 196));
    theme.primary.ink = Some(Color32::WHITE);
    theme.primary.radius = Some(12);
    theme.install(ctx);
}

fn save(ui: &egui::Ui) -> bool {
    let style = ButtonStyle { size: Some(18.0), weight: Some(500.0), ..Default::default() };
    styled_button(ui, rect(20.0, 40.0, 200.0, 52.0), "Save", Kind::Main, &style)
}

let ctx = egui::Context::default();
setup(&ctx);
assert_eq!(Theme::current(&ctx).primary.radius, Some(12));
assert_eq!(Theme::current(&egui::Context::default()).primary.radius, None);
```

### Custom typeface

For a custom TTF, register a named family with egui in your host project. Use this in place of the default fonts installer.

```rust
fn install(ctx: &egui::Context, bytes: &'static [u8]) {
    let mut fonts = egui::FontDefinitions::default();
    let family = egui::FontFamily::Name("Brand".into());
    fonts.font_data.insert("brand".into(), egui::FontData::from_static(bytes).into());
    let mut list = fonts.families[&egui::FontFamily::Proportional].clone();
    list.insert(0, "brand".into());
    fonts.families.insert(family.clone(), list);
    ctx.set_fonts(fonts);
    bitrix_ui::Theme { family, ..Default::default() }.install(ctx);
}
```

Pass `include_bytes!("../assets/Brand.ttf")` as the second argument. The host owns the window background and any explicit colors. QR codes keep their original contrast. Theme changes apply to the widgets on the next frame.

Calling `fonts(ctx)` afterward replaces the definitions. Check Cyrillic, Polish diacritics and German umlauts against the actual font files. Weight changes require a font that supports the requested weight axis.

### Change the theme at runtime

Change the current theme in response to a preference change.

```rust
fn set_accent(ctx: &egui::Context, accent: egui::Color32) {
    let mut theme = bitrix_ui::Theme::current(ctx);
    theme.primary.fill = Some(accent);
    theme.primary.ink = Some(egui::Color32::WHITE);
    theme.primary.radius = Some(14);
    theme.install(ctx);
}
```

The host controls its window background and standard egui widgets. Match them to `Theme::current(ctx).background` where appropriate.

## 3. Place a button in a flexible panel

Most widgets draw at absolute coordinates in egui points. Use an allocated rectangle to participate in the surrounding layout. The following reserves a 48-point row up to 260 points wide.

```rust
fn save(ui: &mut egui::Ui, enabled: bool, label: &str) -> bool {
    use bitrix_ui::{ButtonStyle, Kind, styled_button};
    let size = egui::vec2(ui.available_width().min(260.0), 48.0);
    let (area, _) = ui.allocate_exact_size(size, egui::Sense::hover());
    let style = ButtonStyle {
        size: Some(17.0),
        radius: Some(10),
        ..Default::default()
    };
    let kind = if enabled { Kind::Main } else { Kind::Off };
    styled_button(ui, area, label, kind, &style)
}
```

The rectangle determines the clickable size. `ButtonStyle::size` changes the label size. Each field resolves in order from local override to button kind to built-in default.

| Kind | Theme field | Default fill | Default label |
| --- | --- | --- | --- |
| `Main` | `primary` | text | background |
| `Alt` | `secondary` | surface | text |
| `Off` | `disabled` | surface | muted |

Buttons reserve 16 points of horizontal space around the label. Heights above 50 points select a 16-point label and radius 20. Smaller buttons use 15 and 17. The default weight is 600. Long labels can be ellipsized, so test the longest translation at the smallest supported width.

## Repeated rows

Use a stable record key for repeated actions with the same caption. Keep the interaction area and painted area synchronized.

```rust
fn row_action(ui: &egui::Ui, area: egui::Rect, record: u64, label: &str) -> bool {
    let response = bitrix_ui::hit(ui, ("edit", record), area, label, true);
    let theme = bitrix_ui::Theme::current(ui.ctx());
    bitrix_ui::plate(ui, &response, 12, theme.surface);
    bitrix_ui::text(label)
        .width((area.width() - 16.0).max(0.0))
        .at(ui.painter(), area.center(), egui::Align2::CENTER_CENTER);
    response.clicked()
}
```

## 4. Tune motion

| Setting | Default | Applies to |
| --- | --- | --- |
| `motion.hover` | 0.12 s | Plate and icon hover transitions |
| `motion.toggle` | 0.14 s | Switches and two-option choices |
| `motion.progress` | 0.25 s | Progress tile interpolation |
| `motion.pulse` | 2.4 rad/s | Waiting indicator |

Install `Motion::OFF` for reduced motion. It also stops the fading of menus and the smooth scrolling of egui itself, and the next theme with motion returns the values chosen by the host. For a custom effect, use `transition` with a stable ID and a curve mapping zero to zero and one to one. The custom duration is explicit. Pass zero when the user requests reduced motion. Use one interpolated value to synchronize position, size and color.

### Custom transition

```rust
fn animate(ui: &egui::Ui, open: bool) {
    use bitrix_ui::{rect, transition};
    use egui::{Color32, Id};
    let t = transition(ui.ctx(), Id::unique("drawer"), open, 0.32,
                       |x| x * x * (3.0 - 2.0 * x));
    let area = rect(16.0 + 40.0 * t, 80.0, 100.0 + 60.0 * t, 44.0);
    let fill = Color32::GRAY.lerp_to_gamma(Color32::LIGHT_BLUE, t);
    ui.painter().rect_filled(area, 12, fill);
}
```

## Dropdown

Keep the index in your app state and use a stable, unique key. Open the list with a click, move with the arrow keys and press Enter to select. Escape dismisses the menu. Supply a valid initial index and enough width for your labels.

```rust
fn choose(ui: &egui::Ui, selected: &mut usize) -> bool {
    bitrix_ui::dropdown(ui, "language", bitrix_ui::rect(20.0, 40.0, 192.0, 42.0),
                        "Language", &["English", "Deutsch", "Polski"], selected)
}
```

## 5. Reuse transfer visuals

- `waiting`, `done`, `failed` and `progress` paint at x = 24, y = 56. Pass a finite fraction between 0 and 1 to `progress`. The label and mosaic use the same clamped input. NaN maps to zero.
- `pin_cells` displays up to six digits. For interactive entry see [PIN input and keypad](#pin-input-and-keypad).
- `Qr::new` returns `None` if encoding fails. Offer a copyable link in that case. Use `is_for` to check a cached code. The symbol scales with the smaller side of the plate, preserving its original 312/392 ratio. Small or dense codes may become unreadable. Check at the target screen scale.
- `choice` takes two widths and a right-center anchor. Allow another 6 points for the container and 38 points of height. A true value selects the right option.

## 6. Fonts, icons and motion presets

Call `fonts` at startup. When your app already builds its own font definitions, call `register_fonts(&mut defs)` before `ctx.set_fonts(defs)`. The named families have a proportional fallback chain. `Typeface::Mono` selects JetBrains Mono. You can still select egui's original `FontFamily::Monospace`. See [font sources and icon coverage](assets/README.md).

```rust
use bitrix_ui::{Effects, Easing, IconSet, Motion, Theme, Typeface, fonts};

fn setup(ctx: &egui::Context, reduced_motion: bool) {
    fonts(ctx);
    Theme {
        family: Typeface::Onest.family(),
        motion: if reduced_motion { Motion::OFF } else { Motion::default().speed(1.25) },
        ..Default::default()
    }.install(ctx);
    IconSet::Tabler.install(ctx);
    Effects {
        toggle: Easing::Smooth,
        hover: Easing::EaseOut,
        progress: Easing::Linear,
        pulse_depth: 0.6,
        focus_width: 2.0,
        ..Default::default()
    }.install(ctx);
}
```

Install settings once or when preferences change. The three installers request a repaint. For one glyph use `icon_with` with `IconSet::Bitrix`, `Tabler` or `Phosphor`. For one label, use `text(...).family(Typeface::Manrope.family())`. To adjust character spacing, line height or the overflow marker, use `Text::at_with` and `TextLayout`.

## 7. Forms and feedback

Pass the same key across frames, even if the caption changes. Each control uses the surrounding UI's ID scope. Existing functions with label-based IDs can be wrapped in `ui.push_id`. Use `button_with_id` and `switch_in` to decouple focus and animation state from translated labels.

```rust
use bitrix_ui::{Control, ControlStyle, Easing, rect};

fn form(ui: &mut egui::Ui, name: &mut String, enabled: &mut bool, limit: &mut f32,
        access: &mut usize, tab: &mut usize) {
    let width = ui.available_width().min(360.0);
    let at = |key: &'static str, y| Control::new(key, rect(0.0, y, width, 40.0));
    at("sections", 0.0).tabs(ui, &["Account", "Files", "Access"], tab);
    at("name", 48.0).text_field(ui, "Display name", name, false);
    at("limit-enabled", 96.0).checkbox(ui, "Limit speed", enabled);
    at("rate", 144.0).enabled(*enabled).slider(ui, "MB/s", limit, 0.0..=100.0, 0.5);
    at("private", 192.0).radio(ui, "Private", access, 0);
    at("team", 240.0).radio(ui, "Team", access, 1);
    let style = ControlStyle {
        radius: 5, easing: Some(Easing::EaseOut), duration: Some(0.18),
        ..Default::default()
    };
    Control::new("upload", rect(0.0, 296.0, width, 8.0))
        .style(style).progress_bar(ui, 0.64);
    Control::new("state", rect(0.0, 320.0, 112.0, 32.0)).badge(ui, "Uploading");
    Control::new("busy", rect(120.0, 320.0, 32.0, 32.0)).spinner(ui);
}
```

The example uses absolute coordinates. Reserve space separately when mixing with flow layout. Checkboxes, radio buttons, text fields, sliders and keyed switches return an egui response. Use `.changed()` for value changes. Tabs return a boolean. Tab and Shift+Tab move focus. Space or Enter activates focused choices. Tabs and sliders support horizontal arrows, Home and End. Sliders accept reversed ranges and continuous dragging with a zero step. Set `Control::enabled(false)` for a read-only control. A zero theme duration takes precedence over local durations.

`DropdownStyle::show` adds row height, visible row count, type size, fill, corner and gap overrides. Arrow keys move the cursor and scroll long lists. The default opens up to eight rows. Use `show_with_chevron` with a final argument of `true` to animate the arrow.

## 8. Responsive transfer screens

```rust
use bitrix_ui::{PinStyle, progress_in, rect};

fn transfer(ui: &egui::Ui, id: u64, part: f32, pin: &str) {
    let width = ui.available_width().min(392.0);
    progress_in(ui, id, rect(0.0, 0.0, width, width), part);
    PinStyle { count: 4, mask: Some('•'), gap: 6.0, ..Default::default() }
        .paint(ui.painter(), rect(0.0, width + 16.0, width, 48.0), pin, true);
}
```

Use separate keys and rectangles for concurrent transfers. `waiting_in`, `done_in`, `failed_in` and `progress_in` center a square inside the supplied bounds. The legacy functions use the original screen coordinates. PIN displays support up to 64 cells. Masking changes the drawing only. Keep real credentials out of the playground and generated snippets.

## 9. Compose native egui widgets

Use `ui.add` for flow layout or `ui.place` for explicit bounds. Keep values in your app state and pass fresh widget builders to egui each frame. `Field` adapts the existing checkbox, radio, slider, text field and button renderers to flow layout. The [directory example](playground/src/directory.rs) uses stable source IDs to keep stars attached to the same people when a filter changes.

```rust
use bitrix_ui::{Avatar, Favorite, Field, Identity, Presence, Search, Tokens};

fn person(ui: &mut egui::Ui, query: &mut String, favorite: &mut bool, notify: &mut bool) {
    ui.add(Search::new("person-search", query, "Search").clear_label("Clear"));
    let compact = Tokens { height: 32.0, ..Tokens::current(ui) };
    compact.scope(ui, |ui| {
        let portrait = Avatar::new("Maya Chen").illustration(4).presence(Presence::Online);
        ui.add(Identity::new(portrait, "Design"));
        ui.horizontal(|ui| {
            ui.add(Favorite::new(72, "Star Maya", favorite));
            ui.add(Field::new("notify").checkbox("Notifications", notify));
        });
    });
}
```

Portraits, status dots and stars use Bitrix colors by default. Call `bitrix_ui::DetailPalette::Colorful.install(ctx)` to enable the multicolor palette. Call `bitrix_ui::DetailPalette::Bitrix.install(ctx)` to restore the default. Local overrides through `Avatar::colors`, `Avatar::indicator` and `Favorite::color` take priority.

`Avatar` accepts a host-owned texture. The widget crops to the center of the image. Keep the handle alive while painting. For a group use `AvatarGroup::new(&avatars).limit(4)`. For an empty result use `EmptyState`. For pending data use `Skeleton`. Its pulse follows the current motion setting.

```rust
use bitrix_ui::{Avatar, AvatarGroup};

fn portraits(ui: &mut egui::Ui, image: Option<&egui::TextureHandle>) {
    let mut avatar = Avatar::new("Maya Chen");
    if let Some(texture) = image { avatar = avatar.image(texture); }
    let members = [avatar, Avatar::new("Tao"), Avatar::new("Яна Миронова")];
    ui.add(AvatarGroup::new(&members).limit(2).size(36.0));
}
```

## 10. Separate selection from content

The default segmented tabs share the geometry of the Settings choice. Use `.variant(TabVariant::Underline)` to switch to an underline. Values stay stable across translations and reordering. Keep keys unique. When the application removes the selected value, choose the next available value in application state. An unmatched value leaves the strip unselected. Manual activation lets a user browse with arrows before committing with Enter or Space.

```rust
use bitrix_ui::{Tab, Tabs, TabVariant};

#[derive(Clone, Debug, Eq, PartialEq, Hash)]
enum Section { People, Activity, Admin }

fn sections(ui: &mut egui::Ui, selected: &mut Section) {
    let tabs = [Tab::new(Section::People, "People").count(18),
                Tab::new(Section::Activity, "Activity"),
                Tab::new(Section::Admin, "Admin").disabled()];
    ui.add(Tabs::new("sections", &tabs, selected)
        .manual(true).variant(TabVariant::Segmented));
    match selected {
        Section::People => ui.label("Members"),
        Section::Activity => ui.label("Recent changes"),
        Section::Admin => ui.label("Restricted"),
    };
}
```

## 11. Sort, filter and page records

`Sort<K>` and `Page` contain no UI references. The comparator always describes ascending order. A click cycles through ascending, descending and unsorted. Shift adds a secondary column. Equal rows retain their relative order. For remote data, pass `order.columns()` to your data source and render its result directly in `table.body`. Keep the request and its cancellation logic in the host.

```rust
use bitrix_ui::{Column, Page, Pagination, Sort, Table};

struct File { id: u64, name: String, bytes: u64 }

fn files(ui: &mut egui::Ui, files: &[File], order: &mut Sort<u8>, page: &mut Page) {
    let columns = [Column::new(0, "File").weight(2.0),
                   Column::new(1, "Size").hide_below(260.0)];
    let table = Table::new("files", &columns).row_height(36.0).height(240.0);
    if table.header(ui, order) { page.reset(); }
    let sorted = order.rows(files, |f| f.bytes > 0, |col, a, b| {
        if *col == 0 { a.name.cmp(&b.name) } else { a.bytes.cmp(&b.bytes) }
    });
    table.body(ui, page.slice(&sorted), |file| file.id, |ui, col, file| {
        if *col == 0 { ui.label(&file.name); } else { ui.label(file.bytes.to_string()); }
    });
    if ui.add(Pagination::new("file-pages", page, sorted.len())).changed() {
        ui.ctx().request_repaint();
    }
}
```

`Table` and `VirtualList` use fixed row heights and clip each cell. The rendering callback runs for the visible range plus a small buffer. Filtering still scans the source and sorting still compares the matches. For large inputs cache ordered row indices in the host and recompute them when data, filters or sort keys change.

## 12. Replace the system window frame

`WindowFrame` draws the rounded window of Bitrix Shift with its own header and buttons. Moving, resizing and snapping stay with the window manager. It is opt-in and needs three things: the viewport builder, a transparent clear color and one `show` call on the root `Ui`. On Windows also turn off the system shadow, because it is square and shows behind the rounded corners.

```rust
use bitrix_ui::{FULL, H, W, WindowFrame, app_icon, fonts, text};
use eframe::egui::{Align2, Ui, ViewportBuilder, Visuals};

struct App;

impl eframe::App for App {
    fn clear_color(&self, _: &Visuals) -> [f32; 4] { [0.0; 4] }
    fn ui(&mut self, ui: &mut Ui, _: &mut eframe::Frame) {
        WindowFrame::new("My app").show(ui, |ui| {
            text("Hello").at(ui.painter(), ui.max_rect().min, Align2::LEFT_TOP);
        });
    }
}

fn run() -> eframe::Result {
    let window = ViewportBuilder::default()
        .with_inner_size([W, H])
        .with_min_inner_size([W, FULL])
        .with_icon(app_icon(64));
    let options = eframe::NativeOptions { viewport: WindowFrame::viewport(window), ..Default::default() };
    eframe::run_native("My app", options, Box::new(|cc| {
        fonts(&cc.egui_ctx);
        #[cfg(windows)]
        if let Some(window) = cc.winit_window() {
            WindowFrame::remove_shadow(window);
        }
        Ok(Box::new(App))
    }))
}
```

Use `.resizable(false)` for a window of a fixed size and `.labels([...])` to translate the buttons. `show_with_header` gives the free part of the header to the app. Put `Tabs` of the `TabVariant::Plain` variant there. In a narrow window they fold into one button with a menu.

## 13. Build a settings screen

`Card` draws the surface and makes everything inside it one layer lighter, so that it does not merge with the card. This works for the flow widgets and for functions with a rectangle such as `button`, `switch` and `dropdown`. `Text` reads only the theme: inside your own `Tokens::scope` pass it a color. `Setting` paints a title with an optional note and returns the place for the control.

```rust
use bitrix_ui::{Card, DropZone, Field, Kind, Setting, TileProgress, dropdown, switch};

fn screen(ui: &mut egui::Ui, language: &mut usize, subtitles: &mut bool, part: Option<f32>) {
    if ui.add(DropZone::new("files", "Drop a video here").note("or click to choose")).clicked() {
        // Open the file dialog of the host here.
    }
    for file in ui.input(|input| input.raw.dropped_files.clone()) {
        println!("{}", file.path().display());
    }
    Card::new().rows().show(ui, |ui| {
        let place = Setting::new("Language").control(148.0).show(ui);
        dropdown(ui, "language", place, "Language", &["English", "Deutsch"], language);

        let row = Setting::new("Subtitles").note("Saved next to the video");
        let place = row.control(44.0).show(ui);
        switch(ui, place.right_center(), subtitles, "Subtitles");
    });
    Card::new().show(ui, |ui| {
        ui.add(TileProgress::new("task", part).label("Translation"));
        ui.horizontal(|ui| {
            ui.add(Field::new("stop").fit().button("Stop", Kind::Alt));
            ui.add(Field::new("folder").fit().button("Open folder", Kind::Alt));
        });
    });
}
```

`TileProgress` runs a wave while the share is `None`. Files dropped anywhere in the window arrive in the input of egui, `DropZone` only shows that they are welcome.

## 14. Show pictures, sound and data

The host loads pictures and passes them as `SizedTexture`. While one is missing, pass `None`: its place is kept and the picture fades in later. `Menu` attaches to any response and opens on a secondary click or Shift+F10.

```rust
use bitrix_ui::{Menu, Poster, RateChart, Waveform, WidgetStyle};
use egui::load::SizedTexture;

fn album(ui: &mut egui::Ui, cover: Option<SizedTexture>, wave: &[f32], at: &mut f32, speed: &[f32]) {
    let style = WidgetStyle { width: Some(156.0), ..Default::default() };
    let poster = ui.add(Poster::new("album", "Pacific", cover).badge("New").style(style));
    if let Some(action) = Menu::new(&["Play", "Open folder"]).show(ui, &poster) {
        println!("action {action}");
    }
    if ui.add(Waveform::new("track", wave, at)).changed() {
        println!("seek to {at}");
    }
    ui.add(RateChart::new("speed", speed).label("Download speed"));
}
```

Names that a component announces by default are in Russian, as in Bitrix Shift. Replace them with `.label(...)`, `.labels(...)`, `.clear_label(...)` or `PinLabels` in another language.

The other widgets of this group follow the same pattern: a stable key, borrowed data and an optional `WidgetStyle`. Charts have no text of their own, so pass a name for a screen reader with `.label(...)`: `Spectrum`, `Sparkline` and `ActivityGrid` stay unnamed without it. The [design system](DESIGN_SYSTEM.md) lists every widget with its sizes, states, allowed values and an example, in Russian.

## PIN input and keypad

`PinPad` combines the input, optional heading and 3 × 4 keypad from Bitrix Shift. Its colors come from the nearest `Tokens`, so it also works inside a `Card`. The default width is 392 points and the height is 617. Narrower layouts scale down. Use `.header(false)` when the screen already has a title. Use `.spacing(24.0)` to reduce the gap between the field and the keypad.

Keep one `String` per code in the host. For simple editing use `ui.add(PinPad::new("pair", &mut self.pin))`. The `.show(ui)` form also returns one-frame completion and cancellation events.

```rust
use bitrix_ui::PinPad;

fn pairing(ui: &mut egui::Ui, pin: &mut String, busy: bool, error: Option<&str>) -> bool {
    let result = PinPad::new("pair", pin).busy(busy).error(error).show(ui);
    if result.cancelled {
        pin.clear();
        // Cancel the host operation here.
    }
    result.completed
}
```

Completion means that an edit filled the last cell. The host checks the code and decides whether to close the screen. Set `.busy(true)` during a check to block input while keeping Cancel available. Clear a rejected value once in the host when the error arrives. Passing an error to the widget only changes the hint. Cancel leaves the caller's value intact until the caller handles it.

`PinInput` works independently. It preserves leading zeros, accepts ASCII digits and paste, and supports Backspace. Its length is clamped to 1–64. The input requests focus on click or Tab. The full pad also requests focus on first appearance if available. Use `.autofocus(false)` to opt out. Use unique keys when displaying multiple fields.

```rust
use bitrix_ui::{PinInput, PinStyle};

fn field(ui: &mut egui::Ui, pin: &mut String) {
    let style = PinStyle { count: 4, mask: Some('•'), ..Default::default() };
    ui.add(PinInput::new("code", pin).label("Access code").style(style));
}
```

`NumericKeypad` is independent of the field and emits one action per activation. The host can route the actions to any model. The same label and style overrides work on `PinPad` via `.labels(...)`, `.keypad_style(...)` and `.input_style(...)`.

```rust
use bitrix_ui::{KeypadAction, KeypadStyle, NumericKeypad, PinLabels};

fn keys(ui: &mut egui::Ui, code: &mut String) {
    let labels = PinLabels { cancel: "Cancel", backspace: "Delete digit", ..Default::default() };
    let style = KeypadStyle { row_height: 56.0, gap: 8.0, ..Default::default() };
    let result = NumericKeypad::new("keys").labels(labels).style(style).show(ui);
    match result.action {
        Some(KeypadAction::Digit(c)) if code.len() < 6 => code.push(c),
        Some(KeypadAction::Backspace) => { code.pop(); }
        Some(KeypadAction::Cancel) => code.clear(),
        _ => {}
    }
}
```

The preview uses sample data. Entered digits stay inside the Rust demo state and are omitted from generated snippets. Masking affects rendering only.
