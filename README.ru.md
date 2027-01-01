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

<a href="https://0xdeadca7.github.io/Bitrix-UI/">Демо</a> &nbsp;·&nbsp; <a href="GUIDE.md">Руководство</a> &nbsp;·&nbsp; <a href="DESIGN_SYSTEM.md">Дизайн-система (на английском)</a> &nbsp;·&nbsp; <a href="ARCHITECTURE.md">Архитектура</a> &nbsp;·&nbsp; <a href="CONTRIBUTING.md">Участие</a>

<a href="https://github.com/0xDEADCA7/Bitrix-UI-Compose/blob/main/README.ru.md"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/ru-android-dark.png"><img alt="Версия для Android" src="docs/ru-android.png" height="48"></picture></a>

<a href="README.md">English</a> &nbsp;·&nbsp; <strong>Русский</strong> &nbsp;·&nbsp; <a href="README.de.md">Deutsch</a>

</div>

<img width="100%" alt="Настройки, ввод PIN-кода и ход передачи на Bitrix UI" src="docs/components.png">

Bitrix UI — набор компонентов, на котором построен [Bitrix Shift](https://github.com/0xDEADCA7/Bitrix-Shift). В нём есть кнопки, переключатели, меню, ячейки PIN-кода, QR-коды и состояния передачи. Всё рисуется средствами egui, шрифт — Geist, а внешний вид меняется одной темой.

## Команда, таблицы и навигация

Начните с экрана Team directory в [локальной галерее](playground/README.md). Введите имя или роль, щёлкните по заголовку столбца, затем с зажатым Shift выберите второй столбец. Отметьте людей звёздочкой и перейдите на вкладку Starred. Для загрузки своей картинки откройте Avatar.

| Задача | Компоненты |
| --- | --- |
| Аватары и профили | `Avatar`, `AvatarGroup`, `Presence`, `Identity`, `Favorite` |
| Поиск, фильтры и вкладки | `Search`, `Chip`, `Tabs`, `Tab`, `TabVariant` |
| Таблицы и большие списки | `Table`, `Column`, `VirtualList`, `SortHeader`, `Sort`, `Page`, `Pagination` |
| Загрузка и пустая выдача | `Skeleton`, `EmptyState` |
| Автоматическая раскладка и локальная тема | `Field`, `Tokens::scope` |

[Архитектура и выбор подходов, на английском](DESIGN.md) · [Примеры Rust](GUIDE.md#9-compose-native-egui-widgets) · [Исходники экрана команды](playground/src/directory.rs)

<img width="100%" alt="Справочник команды с аватарами, сортировкой и избранным" src="docs/team.png">

## Экраны, медиа и данные

Эти компоненты сами занимают место в раскладке egui, поэтому экран собирается из вызовов `ui.add`. `WindowFrame` заменяет системный заголовок окна на Windows и Linux.

<img width="24%" alt="Поле для файлов, настройки и ход задачи" src="docs/screenshots/new/Form.png">
<img width="24%" alt="Баннер, обложки, список и меню" src="docs/screenshots/new/Shelf.png">
<img width="24%" alt="Звуковая дорожка, спектр и регуляторы" src="docs/screenshots/new/Signal.png">
<img width="24%" alt="Шаги, график скорости и очередь" src="docs/screenshots/new/Process.png">

| Задача | API |
| --- | --- |
| Блоки экрана | `Card`, `Setting`, `DropZone`, `Field::fit` |
| Каталог с картинками | `Poster`, `Banner`, `Filmstrip`, `ListItem`, `Menu` |
| Звук и данные | `Waveform`, `Spectrum`, `LevelMeter`, `ActivityGrid`, `Sparkline`, `RateChart`, `RingProgress`, `AnimatedCounter` |
| Регуляторы и действия | `Knob`, `RangeSlider`, `HoldButton`, `ReorderList` |
| Прогресс и сообщения | `TileProgress`, `Stepper`, `LoadingCard`, `ToastStack` |
| Окно | `WindowFrame`, `TabVariant::Plain` |

Попробовать их можно в [браузерном демо](https://0xdeadca7.github.io/Bitrix-UI/#waveform) или командой `cargo run --example demo`. Рамка окна есть только в демо для компьютера. [Примеры на Rust](GUIDE.md#12-replace-the-system-window-frame) · [Размеры, состояния и допустимые значения, на английском](DESIGN_SYSTEM.md)

## Новые возможности

В [локальной галерее](playground/README.md) есть восемь новых компонентов. Это флажок, радиокнопки, вкладки, текстовое поле, ползунок, метка статуса, линейный индикатор прогресса и индикатор ожидания. Каждый интерактивный элемент получает ключ, который можно сохранить при смене языка.

Вызовите `fonts(ctx)` при запуске. Для поля `Theme::family` выберите `Typeface::Onest.family()`, `Typeface::Manrope.family()`, `Typeface::Mono.family()` (JetBrains Mono) или оставьте Geist. Иконки меняются через `IconSet::Tabler.install(ctx)`, `IconSet::Phosphor.install(ctx)` или `IconSet::Bitrix.install(ctx)`. [Источники и лицензии](assets/README.md)

В `Effects` задаются кривые переходов, толщина рамки фокуса и интенсивность пульсации. `Motion::default().speed(1.5)` ускоряет анимации в полтора раза. `Motion::OFF` отключает их. Локальные настройки доступны в `ControlStyle`, `DropdownStyle`, `SwitchStyle`, `PinStyle` и `TextLayout`. [Примеры на Rust](GUIDE.md#7-forms-and-feedback)

Новые функции доступны в этой копии. Для подключения укажите локальный путь к библиотеке. В опубликованном теге v0.1.0 этих изменений ещё нет.

## Быстрый старт

Нужны egui 0.38 и Rust с поддержкой редакции 2024. Укажите путь к локальной копии библиотеки.

```sh
cargo add eframe@0.38
cargo add --path ../Bitrix-UI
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
| [Ввод PIN-кода и цифровая клавиатура](GUIDE.md#pin-input-and-keypad) | `PinPad`, `PinInput`, `NumericKeypad` |
| [Шесть ячеек PIN-кода](https://0xdeadca7.github.io/Bitrix-UI/#pin-cells) | `pin_cells` |
| [QR-код со скруглёнными модулями](https://0xdeadca7.github.io/Bitrix-UI/#qr-code) | `Qr` |
| [Состояния передачи](https://0xdeadca7.github.io/Bitrix-UI/#progress) | `waiting`, `progress`, `done`, `failed` |
| [Текст переменной насыщенности](https://0xdeadca7.github.io/Bitrix-UI/#text) | `text` |

Компоненты принимают прямоугольник или точку привязки в единицах egui, поэтому раскладкой управляет ваше приложение. Для произвольных размеров используйте `PinStyle::paint`, `progress_in`, `waiting_in`, `done_in` и `failed_in`. [Размещение в гибких панелях →](GUIDE.md#3-place-a-button-in-a-flexible-panel)

## Демо

[Демо-страница](https://0xdeadca7.github.io/Bitrix-UI/) запускает тот же код на Rust прямо в браузере через WebAssembly. У каждого компонента своя страница: меняйте свойства и копируйте готовый вызов на Rust.

<a href="https://0xdeadca7.github.io/Bitrix-UI/"><img width="100%" alt="Демо: список компонентов, живой просмотр и настройки темы" src="docs/playground.png"></a>

## Ввод PIN-кода

[Готовый экран из Bitrix Shift](src/widgets/pin.rs) подключается одной строкой. Храните `pin` в состоянии приложения как `String`, чтобы сохранить ведущие нули.

```rust
ui.add(bitrix_ui::PinPad::new("pairing", &mut self.pin));
```

Для обработки событий вызовите `.show(ui)` вместо `ui.add`. Флаг `completed` срабатывает при вводе последней цифры, `cancelled` сообщает об отмене. Приложение само проверяет и очищает код. При `.busy(true)` ввод блокируется, кнопка «Отмена» остаётся доступной.

Для собственного экрана используйте `PinInput` и `NumericKeypad` по отдельности. `PinStyle` задаёт длину и маску, `KeypadStyle` управляет размерами и скруглениями клавиш, `PinLabels` хранит подписи. [Примеры на Rust](GUIDE.md#pin-input-and-keypad)

<img width="312" alt="Ввод PIN-кода с шестью ячейками, цифровой клавиатурой, отменой и удалением" src="docs/pin-pad.png">

## Темы

После вызова `bitrix_ui::fonts(ctx)` библиотека использует Geist, исходные иконки Bitrix и светлый акцент `#f4f4f4`. Вкладки повторяют переключатель Private/Public из Settings. Аватары, статусы и звёздочки используют ту же палитру. У ошибок сохранён цвет `#ff8a75`.

В галерее **Theme → Colorful details** включает цветные аватары, статусы и избранное. **Reset** возвращает исходную тему и настройки текущего примера. [Как изменить оформление в Rust, на английском](DESIGN.md#default-look)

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
