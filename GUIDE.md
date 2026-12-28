# Integrating Bitrix UI

[Overview](README.md) · [Architecture](ARCHITECTURE.md) · [Contributing](CONTRIBUTING.md)

## 1. Add the crate

Run these commands in the consuming Rust project.

```sh
cargo add egui@0.38.1
cargo add --git https://github.com/0xDEADCA7/Bitrix-UI --tag v0.1.0
```

For a sibling checkout use `cargo add --path ../bitrix-ui` instead.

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

Install `Motion::OFF` for reduced motion. For a custom effect, use `transition` with a stable ID and a curve mapping zero to zero and one to one. The custom duration is explicit. Pass zero when the user requests reduced motion. Use one interpolated value to synchronize position, size and color.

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

- `waiting`, `done`, `failed` and `progress` paint at x = 24, y = 56. Pass a finite fraction between 0 and 1 to `progress`. The label uses the raw input.
- `pin_cells` displays up to six ASCII digits. Handle keyboard input, paste and submission in the host.
- `Qr::new` returns `None` if encoding fails. Offer a copyable link in that case. Use `is_for` to check a cached code. The symbol is 312 points wide and centered in the supplied plate. Use the original 392-point square to retain its margin.
- `choice` takes two widths and a right-center anchor. Allow another 6 points for the container and 38 points of height. A true value selects the right option.
