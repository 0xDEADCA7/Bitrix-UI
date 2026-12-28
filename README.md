# Bitrix-UI

Native egui 0.38 components from Bitrix. The crate provides the dark palette, Geist typography, vector icons, buttons, focus rings, switches, segmented controls, PIN cells, QR codes and transfer states. No web runtime is required.

[Integration guide](GUIDE.md) · [Architecture](ARCHITECTURE.md) · [Contributing](CONTRIBUTING.md)

## Use in a Rust app

Add the local dependency with `cargo add --path ../bitrix-ui` and use egui 0.38. Call `bitrix_ui::fonts(ctx)` once at startup. This installs the default font set with Geist first.

```rust
use bitrix_ui::{button, rect, Kind};

fn toolbar(ui: &egui::Ui) -> bool {
    button(ui, rect(24.0, 60.0, 240.0, 56.0), "Continue", Kind::Main)
}
```

Coordinates are absolute egui points. Give each visible text button a unique label across the context or use [explicit IDs for repeated rows](GUIDE.md#repeated-rows). The full-screen helpers use the original 440 × 692 layout. Use the individual widgets for other sizes. Pass translated labels from the host application.

Run `cargo test --locked` to check layout, icon generation and QR encoding.

## One theme per egui context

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

## Motion

Set `theme.motion.hover`, `toggle`, `progress` in seconds or `pulse` in radians per second. Install `theme.motion = bitrix_ui::Motion::OFF` for static library widgets. For custom motion use a stable egui ID per animated value and draw each frame.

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
