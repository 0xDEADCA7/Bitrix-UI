<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/mark-dark.svg">
  <img alt="" src="docs/mark.svg" width="72">
</picture>

# Bitrix UI

**Тёмные минималистичные компоненты egui для приложений на Rust**

[![CI](https://github.com/0xDEADCA7/Bitrix-UI/actions/workflows/ci.yml/badge.svg)](https://github.com/0xDEADCA7/Bitrix-UI/actions/workflows/ci.yml)
[![egui 0.38](https://img.shields.io/badge/egui-0.38-444)](https://github.com/emilk/egui)
[![GPLv3](https://img.shields.io/badge/license-GPLv3-444)](LICENSE)

<a href="https://0xdeadca7.github.io/Bitrix-UI/">Демо</a> &nbsp;·&nbsp; <a href="GUIDE.md">Руководство</a> &nbsp;·&nbsp; <a href="ARCHITECTURE.md">Архитектура</a> &nbsp;·&nbsp; <a href="CONTRIBUTING.md">Участие</a>

<a href="README.md">English</a> &nbsp;·&nbsp; <strong>Русский</strong> &nbsp;·&nbsp; <a href="README.de.md">Deutsch</a>

</div>

<img width="100%" alt="Настройки, ввод PIN-кода и ход передачи на Bitrix UI" src="docs/components.png">

Bitrix UI — набор компонентов, на котором построен [Bitrix Shift](https://github.com/0xDEADCA7/Bitrix-Shift). В нём есть кнопки, переключатели, меню, ячейки PIN-кода, QR-коды и состояния передачи. Всё рисуется средствами egui, шрифт — Geist, а внешний вид меняется одной темой.

## Быстрый старт

Нужны egui 0.38 и Rust с поддержкой редакции 2024. Добавьте библиотеку с GitHub.

```sh
cargo add eframe@0.38
cargo add --git https://github.com/0xDEADCA7/Bitrix-UI --tag v0.1.0
```

Замените `src/main.rs` и выполните `cargo run`.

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

## Компоненты

| Компонент | API |
| --- | --- |
| [Кнопки](https://0xdeadca7.github.io/Bitrix-UI/#button) | `button`, `styled_button` |
| [Кнопки-иконки, 17 векторных иконок](https://0xdeadca7.github.io/Bitrix-UI/#icon-button) | `icon_button`, `icon` |
| [Переключатель, выбор из двух](https://0xdeadca7.github.io/Bitrix-UI/#switch) | `switch`, `choice` |
| [Выпадающий список с управлением с клавиатуры](https://0xdeadca7.github.io/Bitrix-UI/#dropdown) | `dropdown` |
| [Шесть ячеек PIN-кода](https://0xdeadca7.github.io/Bitrix-UI/#pin-cells) | `pin_cells` |
| [QR-код со скруглёнными модулями](https://0xdeadca7.github.io/Bitrix-UI/#qr-code) | `Qr` |
| [Состояния передачи](https://0xdeadca7.github.io/Bitrix-UI/#progress) | `waiting`, `progress`, `done`, `failed` |
| [Текст переменной насыщенности](https://0xdeadca7.github.io/Bitrix-UI/#text) | `text` |

Компоненты принимают прямоугольник или точку привязки в единицах egui, поэтому раскладкой управляет ваше приложение. Ячейки PIN-кода и состояния передачи рассчитаны на кадр шириной 440 точек. [Размещение в гибких панелях →](GUIDE.md#3-place-a-button-in-a-flexible-panel)

## Демо

[Демо-страница](https://0xdeadca7.github.io/Bitrix-UI/) запускает тот же код на Rust прямо в браузере через WebAssembly. У каждого компонента своя страница: меняйте свойства и копируйте готовый вызов на Rust.

<a href="https://0xdeadca7.github.io/Bitrix-UI/"><img width="100%" alt="Демо: список компонентов, живой просмотр и настройки темы" src="docs/playground.png"></a>

## Темы

Тема относится к одному контексту egui и применяется со следующего кадра.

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

Цвет `text` также заполняет главные кнопки, переключатели и плитки прогресса. Отдельной кнопке можно задать свой `ButtonStyle`. [Шрифты, анимация и стили отдельных элементов →](GUIDE.md#2-configure-typography-and-colors)

## Разработка

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
```

Как запустить демо у себя, описано в [playground/README.md](playground/README.md).

## Лицензия

[GPLv3](LICENSE). Встроенный шрифт Geist распространяется по лицензии [SIL Open Font License](playground/site/geist-license.txt).
