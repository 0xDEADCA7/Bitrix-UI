<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/mark-dark.svg">
  <img alt="" src="docs/mark.svg" width="72">
</picture>

# Bitrix UI

**Dunkle, minimalistische egui-Komponenten für Rust-Desktop-Apps**

[![CI](https://github.com/0xDEADCA7/Bitrix-UI/actions/workflows/ci.yml/badge.svg)](https://github.com/0xDEADCA7/Bitrix-UI/actions/workflows/ci.yml)
[![egui 0.38](https://img.shields.io/badge/egui-0.38-444)](https://github.com/emilk/egui)
[![GPLv3](https://img.shields.io/badge/license-GPLv3-444)](LICENSE)

<a href="https://0xdeadca7.github.io/Bitrix-UI/">Playground</a> &nbsp;·&nbsp; <a href="GUIDE.md">Anleitung</a> &nbsp;·&nbsp; <a href="DESIGN_SYSTEM.md">Designsystem (Russisch)</a> &nbsp;·&nbsp; <a href="ARCHITECTURE.md">Architektur</a> &nbsp;·&nbsp; <a href="CONTRIBUTING.md">Mitwirken</a>

<a href="https://github.com/0xDEADCA7/Bitrix-UI-Compose"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/de-android-dark.png"><img alt="Android-Version" src="docs/de-android.png" height="48"></picture></a>

<a href="README.md">English</a> &nbsp;·&nbsp; <a href="README.ru.md">Русский</a> &nbsp;·&nbsp; <strong>Deutsch</strong>

</div>

<img width="100%" alt="Einstellungen, PIN-Eingabe und Übertragungsfortschritt mit Bitrix UI" src="docs/components.png">

Bitrix UI ist der Komponentensatz hinter [Bitrix Shift](https://github.com/0xDEADCA7/Bitrix-Shift). Er enthält Buttons, Schalter, Menüs, PIN-Felder, QR-Codes und Übertragungszustände, gezeichnet mit egui und gesetzt in Geist. Das Aussehen steuert ein einziges Theme.

## Teamverzeichnis und Tabellen

Die lokale Vorschau startet mit einem durchsuchbaren Teamverzeichnis. Probieren Sie Avatare, Favoriten, Tabs, mehrstufige Sortierung mit Umschalt-Klick und virtuelle Listen aus. [Rust-Beispiele](GUIDE.md#9-compose-native-egui-widgets) · [Quellcode](playground/src/directory.rs)

<img width="100%" alt="Teamverzeichnis mit Avataren, Sortierung und Favoriten" src="docs/team.png">

## Bildschirme, Medien und Daten

Diese Komponenten belegen ihren Platz im egui-Layout selbst. Ein Bildschirm besteht daher aus `ui.add`-Aufrufen. `WindowFrame` ersetzt die Titelleiste des Systems unter Windows und Linux.

<img width="24%" alt="Ablagefeld, Einstellungen und eine laufende Aufgabe" src="docs/screenshots/new/Form.png">
<img width="24%" alt="Banner, Cover, Liste und Menü" src="docs/screenshots/new/Shelf.png">
<img width="24%" alt="Wellenform, Spektrum und Regler" src="docs/screenshots/new/Signal.png">
<img width="24%" alt="Schritte, Geschwindigkeitsdiagramm und Warteschlange" src="docs/screenshots/new/Process.png">

| Bereich | API |
| --- | --- |
| Bildschirmblöcke | `Card`, `Setting`, `DropZone`, `Field::fit` |
| Katalog mit Bildern | `Poster`, `Banner`, `Filmstrip`, `ListItem`, `Menu` |
| Ton und Daten | `Waveform`, `Spectrum`, `LevelMeter`, `ActivityGrid`, `Sparkline`, `RateChart`, `RingProgress`, `AnimatedCounter` |
| Regler und Aktionen | `Knob`, `RangeSlider`, `HoldButton`, `ReorderList` |
| Fortschritt und Meldungen | `TileProgress`, `Stepper`, `LoadingCard`, `ToastStack` |
| Fenster | `WindowFrame`, `TabVariant::Plain` |

Sie lassen sich im [Playground](https://0xdeadca7.github.io/Bitrix-UI/#waveform) oder mit `cargo run --example demo` ausprobieren. Den Fensterrahmen zeigt nur die Desktop-Demo. [Rust-Beispiele](GUIDE.md#12-replace-the-system-window-frame) · [Größen, Zustände und zulässige Werte, auf Russisch](DESIGN_SYSTEM.md)

## Erweiterte Komponenten

Die [lokale Vorschau](playground/README.md) zeigt acht neue Komponenten. Dazu gehören Kontrollkästchen, Optionsfelder, Tabs, Textfelder, Schieberegler, Statusmarken, Fortschrittsbalken und Ladeindikatoren. [Beispiele](GUIDE.md#7-forms-and-feedback)

Geist, Manrope, Onest und JetBrains Mono stehen zusammen mit den Symbolen von Bitrix, Tabler und Phosphor Fill zur Verfügung. [Lizenzen](assets/README.md) Die neuen Funktionen sind in dieser lokalen Version enthalten. Das veröffentlichte Tag v0.1.0 enthält sie noch nicht.

## Schnellstart

Benötigt werden egui 0.38 und eine Rust-2024-Toolchain. Fügen Sie die Bibliothek aus dem benachbarten Verzeichnis hinzu.

```sh
cargo add eframe@0.38
cargo add --path ../Bitrix-UI
```

Ersetzen Sie `src/main.rs` und starten Sie `cargo run`.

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

## Komponenten

| Komponente | API |
| --- | --- |
| [Buttons](https://0xdeadca7.github.io/Bitrix-UI/#button) | `button`, `styled_button` |
| [Icon-Buttons, 17 Vektor-Icons](https://0xdeadca7.github.io/Bitrix-UI/#icon-button) | `icon_button`, `icon` |
| [Schalter, Auswahl aus zwei Optionen](https://0xdeadca7.github.io/Bitrix-UI/#switch) | `switch`, `choice` |
| [Dropdown mit Tastaturbedienung](https://0xdeadca7.github.io/Bitrix-UI/#dropdown) | `dropdown` |
| [PIN-Eingabe und Ziffernblock](GUIDE.md#pin-input-and-keypad) | `PinPad`, `PinInput`, `NumericKeypad` |
| [PIN-Anzeige mit sechs Feldern](https://0xdeadca7.github.io/Bitrix-UI/#pin-cells) | `pin_cells` |
| [QR-Code mit abgerundeten Modulen](https://0xdeadca7.github.io/Bitrix-UI/#qr-code) | `Qr` |
| [Übertragungszustände](https://0xdeadca7.github.io/Bitrix-UI/#progress) | `waiting`, `progress`, `done`, `failed` |
| [Text mit variabler Strichstärke](https://0xdeadca7.github.io/Bitrix-UI/#text) | `text` |

Widgets erhalten ein Rechteck oder einen Ankerpunkt in egui-Punkten. Das Layout bleibt bei Ihrer App. Mit `PinStyle::paint` und den Funktionen mit der Endung `_in` wählen Sie die Größe frei. [Widgets in flexiblen Panels →](GUIDE.md#3-place-a-button-in-a-flexible-panel)

## Playground

Der [Playground](https://0xdeadca7.github.io/Bitrix-UI/) führt denselben Rust-Code per WebAssembly im Browser aus. Jede Komponente hat eine eigene Seite mit einstellbaren Eigenschaften und dem passenden Rust-Aufruf zum Kopieren.

<a href="https://0xdeadca7.github.io/Bitrix-UI/"><img width="100%" alt="Playground mit Komponentenliste, Live-Vorschau und Theme-Einstellungen" src="docs/playground.png"></a>

## Themes

Ein Theme gehört zu einem egui-Kontext und gilt ab dem nächsten Frame.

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

`text` füllt auch primäre Buttons, Schalter und Fortschrittskacheln. Einzelne Buttons nehmen einen eigenen `ButtonStyle` an. [Schriften, Animation und Stile einzelner Widgets →](GUIDE.md#2-configure-typography-and-colors)

## Entwicklung

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
```

Den lokalen Start des Playgrounds beschreibt [playground/README.md](playground/README.md).

## Lizenz

[GPLv3](LICENSE). Die enthaltene Schrift Geist steht unter der [SIL Open Font License](playground/site/geist-license.txt).
