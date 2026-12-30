# Architecture

[Overview](README.md) · [Integration guide](GUIDE.md) · [Contributing](CONTRIBUTING.md)

Bitrix UI is a Rust 2024 crate for egui 0.38. The host supplies the window, renderer, application state, event loop and translations. The library produces egui paint commands and interaction responses. It has no dependency on the Bitrix executable or its network engine.

## Native composition

The [egui Widget contract](https://docs.rs/egui/latest/egui/widgets/trait.Widget.html) is the extension point for new widgets. Most consume borrowed app state and return a response. Use a container with callbacks for multi-cell views. `Tokens::scope` uses transient UI stack tags for local styles. The host chooses how to persist values and handle asynchronous work.

| Module | Responsibility |
| --- | --- |
| [data](src/data.rs) | Stable, typed sorting and bounded page ranges with no UI dependency |
| [widgets](src/widgets/mod.rs) | Scoped visual tokens and layout helpers |
| [fields](src/widgets/fields.rs) | Flow adapters for legacy controls, search and toggles |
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
| [src/buttons.rs](src/buttons.rs), [src/controls.rs](src/controls.rs), [src/dropdown.rs](src/dropdown.rs) | Hit testing, forms, keyboard selection and feedback |
| [src/transfer.rs](src/transfer.rs), [src/qr.rs](src/qr.rs) | Scalable PIN, transfer and QR visuals |
| [src/theme.rs](src/theme.rs) | Context theme storage, button overrides, metrics, motion settings and custom transitions |
| [src/widgets](src/widgets/mod.rs) | Layout-aware widgets, their shared style and input helpers |
| [src/window.rs](src/window.rs) | Optional native window frame |
| [Cargo.toml](Cargo.toml) | egui, QR encoder and bundled Geist font dependencies |
| [GUIDE.md](GUIDE.md) | Integration guide, compiled as documentation tests |
| [DESIGN_SYSTEM.md](DESIGN_SYSTEM.md), [AGENTS.md](AGENTS.md) | Exact style rules for AI agents, in Russian. Tables are checked against the code |
| [playground](playground/README.md) | Browser page built from the library with WebAssembly |

## Ownership and identity

`Theme::install` stores a temporary value in one egui context and requests repaint. `Theme::current` returns a copy of the active configuration or the default theme. The host can replace it at runtime and must reinstall saved preferences on a new context.

Widget IDs are scoped with `ui.make_persistent_id`. Legacy convenience functions use the caption inside that scope. For repeated or localized labels, use a stable application key with `Control`, `button_with_id`, `switch_in` or a surrounding `ui.push_id`. Keep one key per record and action.

## Rendering boundaries

- **Typography.** `Text::at` creates a layout job with a variable weight axis, row limit, ellipsis and alignment. The renderer uses the selected family and its fallback chain.
- **Color.** The theme supplies colors at paint time. Passing a color explicitly takes precedence. The QR painter uses the original light and dark constants to preserve contrast.
- **Geometry.** Reusable controls accept rectangles or anchors. The original transfer functions delegate to rectangle-based variants. Those center a square and scale the contents relative to 392 points.
- **Motion.** The context stores independent interpolation state by widget ID. `Motion` supplies timings and `Effects` provides easing, focus and feedback settings. The waiting indicator samples time and requests a redraw after 16 ms while its pulse is active. Each `progress_in` instance uses its own key.
- **Data.** A `Qr` owns its original string and encoded cells. The host can cache it until the string changes. PIN input, link generation, validation and any data transfer belong to the host.
