<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/mark-dark.svg">
  <img alt="" src="docs/mark.svg" width="72">
</picture>

# Bitrix UI

**Dark, minimal egui components for Rust desktop apps**

[![CI](https://github.com/0xDEADCA7/Bitrix-UI/actions/workflows/ci.yml/badge.svg)](https://github.com/0xDEADCA7/Bitrix-UI/actions/workflows/ci.yml)
[![egui 0.38](https://img.shields.io/badge/egui-0.38-444)](https://github.com/emilk/egui)
[![GPLv3](https://img.shields.io/badge/license-GPLv3-444)](LICENSE)

<a href="https://0xdeadca7.github.io/Bitrix-UI/">Playground</a> &nbsp;·&nbsp; <a href="GUIDE.md">Guide</a> &nbsp;·&nbsp; <a href="DESIGN_SYSTEM.md">Design system (Russian)</a> &nbsp;·&nbsp; <a href="ARCHITECTURE.md">Architecture</a> &nbsp;·&nbsp; <a href="CONTRIBUTING.md">Contributing</a>

<a href="https://github.com/0xDEADCA7/Bitrix-UI-Compose"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/en-android-dark.png"><img alt="Android version" src="docs/en-android.png" height="48"></picture></a>

<strong>English</strong> &nbsp;·&nbsp; <a href="README.ru.md">Русский</a> &nbsp;·&nbsp; <a href="README.de.md">Deutsch</a>

</div>

<img width="100%" alt="Settings, PIN entry and transfer progress built with Bitrix UI" src="docs/components.png">

Bitrix UI is the component set behind [Bitrix Shift](https://github.com/0xDEADCA7/Bitrix-Shift). It covers buttons, switches, menus, PIN cells, QR codes and transfer states, drawn with egui and set in Geist. Restyle everything through one theme.

## People, tables and navigation

The local playground opens on a searchable team directory. Try Shift-click sorting, starred members, compact rows and the loading state. [Try the egui builders](GUIDE.md#9-compose-native-egui-widgets) or inspect the [screen source](playground/src/directory.rs).

| Area | API |
| --- | --- |
| Identity | `Avatar`, `AvatarGroup`, `Presence`, `Identity`, `Favorite` |
| Search and filters | `Search`, `Chip`, `Tabs`, `Tab`, `TabVariant` |
| Data | `Table`, `Column`, `VirtualList`, `SortHeader`, `Sort`, `Page`, `Pagination` |
| Loading and empty results | `Skeleton`, `EmptyState` |
| Native layout and scoped styling | `Field`, `Tokens::scope` |

<img width="100%" alt="Team directory with mixed avatars, sortable columns and favorites" src="docs/team.png">

## Screens, media and data

These widgets take their place in the egui layout, so a screen is a list of `ui.add` calls. `WindowFrame` replaces the system title bar on Windows and Linux.

<img width="24%" alt="Drop zone, settings and a running task" src="docs/screenshots/new/Form.png">
<img width="24%" alt="Banner, covers, a list and a menu" src="docs/screenshots/new/Shelf.png">
<img width="24%" alt="Waveform, spectrum and dials" src="docs/screenshots/new/Signal.png">
<img width="24%" alt="Steps, a rate chart and a queue" src="docs/screenshots/new/Process.png">

| Area | API |
| --- | --- |
| Screen blocks | `Card`, `Setting`, `DropZone`, `Field::fit` |
| Catalog with pictures | `Poster`, `Banner`, `Filmstrip`, `ListItem`, `Menu` |
| Sound and data | `Waveform`, `Spectrum`, `LevelMeter`, `ActivityGrid`, `Sparkline`, `RateChart`, `RingProgress`, `AnimatedCounter` |
| Controls and actions | `Knob`, `RangeSlider`, `HoldButton`, `ReorderList` |
| Progress and messages | `TileProgress`, `Stepper`, `LoadingCard`, `ToastStack` |
| Window | `WindowFrame`, `TabVariant::Plain` |

Try them in the [playground](https://0xdeadca7.github.io/Bitrix-UI/#waveform) or with `cargo run --example demo`. The window frame is only in the desktop demo. [Rust examples](GUIDE.md#12-replace-the-system-window-frame) · [Sizes, states and allowed values, in Russian](DESIGN_SYSTEM.md)

## Extended controls

This checkout adds eight [keyed controls](GUIDE.md#7-forms-and-feedback). Try checkboxes, radio buttons, tabs, text fields, sliders, badges, progress bars and spinners in the [local playground](playground/README.md). Select Geist, Onest, Manrope or JetBrains Mono and the Bitrix, Tabler or Phosphor Fill icon pack. [Licenses and coverage](assets/README.md)

Use [motion presets](GUIDE.md#6-fonts-icons-and-motion-presets) or override easing and duration per control. The original APIs remain available. The examples below use a local checkout because the v0.1.0 release predates these changes.

## Quick start

You need egui 0.38 and a Rust 2024 toolchain. Use the sibling checkout below.

```sh
cargo add eframe@0.38
cargo add --path ../Bitrix-UI
```

Then replace `src/main.rs` and run `cargo run`.

```rust
use bitrix_ui::{BG, Kind, button, fonts, rect, switch, text};
use eframe::egui::{self, Align2, pos2};

struct App {
    pin: bool,
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _: &mut eframe::Frame) {
        ui.painter().rect_filled(ui.max_rect(), 0, BG);
        text("Require PIN").at(ui.painter(), pos2(24.0, 48.0), Align2::LEFT_CENTER);
        switch(ui, pos2(416.0, 48.0), &mut self.pin, "Require PIN");

        if button(ui, rect(24.0, 96.0, 392.0, 56.0), "Continue", Kind::Main) {
            println!("PIN required: {}", self.pin);
        }
    }
}

fn main() -> eframe::Result {
    let window = egui::ViewportBuilder::default().with_inner_size([440.0, 176.0]);
    let options = eframe::NativeOptions { viewport: window, ..Default::default() };
    eframe::run_native("Hello", options, Box::new(|cc| {
        fonts(&cc.egui_ctx);
        Ok(Box::new(App { pin: true }))
    }))
}
```

## Components

| Component | API |
| --- | --- |
| [Buttons](https://0xdeadca7.github.io/Bitrix-UI/#button) | `button`, `styled_button` |
| [Icon buttons, 17 vector icons](https://0xdeadca7.github.io/Bitrix-UI/#icon-button) | `icon_button`, `icon` |
| [Switch, two-option choice](https://0xdeadca7.github.io/Bitrix-UI/#switch) | `switch`, `choice` |
| [Dropdown with keyboard selection](https://0xdeadca7.github.io/Bitrix-UI/#dropdown) | `dropdown` |
| [PIN entry and numeric keypad](GUIDE.md#pin-input-and-keypad) | `PinPad`, `PinInput`, `NumericKeypad` |
| [Six-cell PIN display](https://0xdeadca7.github.io/Bitrix-UI/#pin-cells) | `pin_cells` |
| [QR code with rounded modules](https://0xdeadca7.github.io/Bitrix-UI/#qr-code) | `Qr` |
| [Transfer states](https://0xdeadca7.github.io/Bitrix-UI/#progress) | `waiting`, `progress`, `done`, `failed` |
| [Variable-weight text](https://0xdeadca7.github.io/Bitrix-UI/#text) | `text` |

Widgets take a rectangle or an anchor in egui points, so your app keeps control of the layout. Use `PinStyle::paint` and the `*_in` transfer functions for custom bounds. [Placing widgets in flexible panels →](GUIDE.md#3-place-a-button-in-a-flexible-panel)

## Playground

The [playground](https://0xdeadca7.github.io/Bitrix-UI/) runs the same Rust code in the browser through WebAssembly. Every component has its own page with live properties and the matching Rust call to copy.

<a href="https://0xdeadca7.github.io/Bitrix-UI/"><img width="100%" alt="Playground with component list, live preview and theme controls" src="docs/playground.png"></a>

## Theming

A theme belongs to one egui context and applies from the next frame.

```rust
use bitrix_ui::{TEXT, Theme};
use egui::Color32;

fn mint(ctx: &egui::Context) {
    let mut theme = Theme::default();
    theme.text = Color32::from_rgb(112, 229, 187);
    theme.secondary.ink = Some(TEXT);
    theme.primary.radius = Some(12);
    theme.install(ctx);
}
```

`text` also fills primary buttons, switches and progress tiles. Individual buttons accept their own `ButtonStyle`. [Fonts, motion and per-widget styles →](GUIDE.md#2-configure-typography-and-colors)

## Development

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
```

To run the playground locally, see [playground/README.md](playground/README.md).

## License

[GPLv3](LICENSE). The bundled Geist font is licensed under the [SIL Open Font License](playground/site/geist-license.txt).
