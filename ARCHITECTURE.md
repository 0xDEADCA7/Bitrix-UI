# Architecture

[Overview](README.md) · [Integration guide](GUIDE.md) · [Contributing](CONTRIBUTING.md)

Bitrix UI is a Rust 2024 crate for egui 0.38. The host supplies the window, renderer, application state, event loop and translations. The library produces egui paint commands and interaction responses. It has no dependency on the Bitrix executable or its network engine.

## Native composition

The [egui Widget contract](https://docs.rs/egui/latest/egui/widgets/trait.Widget.html) is the extension point for new widgets. Most consume borrowed app state and return a response. Use a container with callbacks for multi-cell views. `Tokens::scope` uses transient UI stack tags for local styles. Every component reads its colors from the nearest `Tokens`, which come from the theme when there is no scope. Only `Text`, which draws with a bare painter, and `WindowFrame`, which is the root, read the theme. The host chooses how to persist values and handle asynchronous work.

| Module | Responsibility |
| --- | --- |
| [data](src/data.rs) | Stable, typed sorting and bounded page ranges with no UI dependency |
| [widgets](src/widgets/mod.rs), [visual](src/widgets/visual.rs) | Layout helpers, `WidgetStyle` and what it resolves to: tokens, metrics and feedback |
| [fields](src/widgets/fields.rs) | Flow adapters for the rectangle API, search and toggles |
| [actions](src/widgets/actions.rs), [dials](src/widgets/dials.rs) | Hold to confirm, reordering, a knob and a range of two thumbs |
| [audio](src/widgets/audio.rs), [charts](src/widgets/charts.rs), [counter](src/widgets/counter.rs) | Sound tracks and levels, activity, trends, rates and rolling numbers |
| [status](src/widgets/status.rs) | Steps, toasts, a line of tiles and loading placeholders |
| [pin](src/widgets/pin.rs) | PIN field, keypad and the whole screen |
| [tabs](src/widgets/tabs.rs) | Shared rendering, focus and selection for keyed and indexed tabs |
| [avatar](src/widgets/avatar.rs) | Texture cropping, grapheme-aware initials and illustrated identities |
| [media](src/widgets/media.rs), [menu](src/widgets/menu.rs) | Catalog covers, banners, side list rows and their action menu |
| [card](src/widgets/card.rs), [drop](src/widgets/drop.rs) | Screen blocks, rows of settings and a place for files |
| [collection](src/widgets/collection.rs), [table](src/widgets/table.rs) | Virtualized rows, typed columns, header interactions and feedback |
| [directory](playground/src/directory.rs) | An application example with its own data, state and responsive layout |

See the [design notes and references in Russian](DESIGN.ru.md) for the reasoning and the [integration guide](GUIDE.md#9-compose-native-egui-widgets) for tested examples.

## How a frame works

1. The host reads application state, reserves space and passes coordinates, labels and values to a widget.
2. Interactive widgets register a hit region with egui. For example, `styled_button` uses `hit` to create a response and expose an accessible label.
3. The widget reads the current theme and resolves any per-widget overrides. The egui context holds temporary animation state keyed by widget ID.
4. The widget paints the background, feedback and text. A button returns a click. A switch updates its borrowed boolean and returns whether it was clicked. The host decides whether to persist a change or start work.

### Code map

| Location | Responsibility |
| --- | --- |
| [src/lib.rs](src/lib.rs) | Public exports, original screen metrics and application mark |
| [src/assets.rs](src/assets.rs), [assets](assets/README.md) | Font registration, fallback chains and icon selection |
| [src/typography.rs](src/typography.rs), [src/icons.rs](src/icons.rs) | Text layout and glyph or vector drawing |
| [src/tokens.rs](src/tokens.rs) | Semantic colors and sizes of a subtree, the only source of style |
| [src/input.rs](src/input.rs), [src/paint.rs](src/paint.rs) | Shared keyboard and pointer rules, feedback, focus ring, arrows and the pulse |
| [src/buttons.rs](src/buttons.rs), [src/controls.rs](src/controls.rs), [src/dropdown.rs](src/dropdown.rs) | The rectangle API: buttons, switches, forms and lists |
| [src/transfer.rs](src/transfer.rs), [src/qr.rs](src/qr.rs) | Scalable PIN, transfer and QR visuals |
| [src/theme.rs](src/theme.rs) | Context theme storage, button overrides, metrics, effects, motion settings and custom transitions |
| [src/widgets](src/widgets/mod.rs) | Layout-aware widgets, their shared style and input helpers |
| [src/window.rs](src/window.rs) | Optional native window frame |
| [Cargo.toml](Cargo.toml) | egui, QR encoder and bundled Geist font. On Windows also winit, already a part of eframe, for the window shadow |
| [GUIDE.md](GUIDE.md) | Integration guide, compiled as documentation tests |
| [DESIGN_SYSTEM.md](DESIGN_SYSTEM.md), [AGENTS.md](AGENTS.md) | Exact style rules for AI agents, in Russian. Tables are checked against the code |
| [playground](playground/README.md) | Browser page built from the library with WebAssembly |

### Layers

Dependencies go one way. A test keeps the lower layers free of `widgets`.

1. `theme` and `tokens`: values.
2. `typography`, `icons`, `input` and `paint`: drawing and input without a component of their own.
3. `buttons`, `controls`, `dropdown` and `transfer`: components that take a rectangle.
4. `widgets`: components that take their place in a layout. `Control::tabs` is defined here, next to `Tabs`, because both share one renderer.
5. `window`: the frame around the whole application.

## Ownership and identity

`Theme::install` stores a temporary value in one egui context and requests repaint. `Theme::current` returns a copy of the active configuration or the default theme. The host can replace it at runtime and must reinstall saved preferences on a new context.

Widget IDs are scoped with `ui.make_persistent_id`. Legacy convenience functions use the caption inside that scope. For repeated or localized labels, use a stable application key with `Control`, `button_with_id`, `switch_in` or a surrounding `ui.push_id`. Keep one key per record and action.

## Rendering boundaries

- **Typography.** `Text::at` creates a layout job with a variable weight axis, row limit, ellipsis and alignment. The renderer uses the selected family and its fallback chain.
- **Color.** The theme supplies colors at paint time. Passing a color explicitly takes precedence. The QR painter uses the original light and dark constants to preserve contrast.
- **Geometry.** Reusable controls accept rectangles or anchors. The original transfer functions delegate to rectangle-based variants. Those center a square and scale the contents relative to 392 points.
- **Motion.** The context stores independent interpolation state by widget ID. `Motion` supplies timings and `Effects` provides easing, focus and feedback settings. Everything that waits takes its rhythm from `Pulse`, which requests the next redraw after 16 or 33 ms and is absent when motion is off. Each `progress_in` instance uses its own key.
- **Data.** A `Qr` owns its original string and encoded cells. The host can cache it until the string changes. PIN input, link generation, validation and any data transfer belong to the host.
