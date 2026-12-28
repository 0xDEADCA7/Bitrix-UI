# Architecture

[Overview](README.md) · [Integration guide](GUIDE.md) · [Contributing](CONTRIBUTING.md)

Bitrix UI is a Rust 2024 crate for egui 0.38. The host supplies the window, renderer, application state, event loop and translations. The library produces egui paint commands and interaction responses. It has no dependency on the Bitrix executable or its network engine.

## How a frame works

1. The host reads application state, reserves space and passes coordinates, labels and values to a widget.
2. Interactive widgets register a hit region with egui. For example, `styled_button` uses `hit` to create a response and expose an accessible label.
3. The widget reads the current theme and resolves any per-widget overrides. The egui context holds temporary animation state keyed by widget ID.
4. The widget paints the background, feedback and text. A button returns a click. A switch updates its borrowed boolean and returns whether it was clicked. The host decides whether to persist a change or start work.

### Code map

| Location | Responsibility |
| --- | --- |
| [src/lib.rs](src/lib.rs) | Public exports, metrics, fonts, text layout, vector icons, controls, QR encoding and transfer panels |
| [src/theme.rs](src/theme.rs) | Context theme storage, button overrides, motion settings and custom transitions |
| [Cargo.toml](Cargo.toml) | egui, QR encoder and bundled Geist font dependencies |
| [GUIDE.md](GUIDE.md) | Integration guide, compiled as documentation tests |
| [playground](playground/README.md) | Browser page built from the library with WebAssembly |

## Ownership and identity

`Theme::install` stores a temporary value in one egui context and requests repaint. `Theme::current` returns a copy of the active configuration or the default theme. The host can replace it at runtime and must reinstall saved preferences on a new context.

A text button uses its label as part of a global egui ID. Switches use their labels and segmented controls use their titles. Two visible controls of the same kind with identical labels can interfere across panels. Changing language may also reset focus or hover state. For lists, compose controls with `hit` and an explicit, stable record key. See the [repeated row example](GUIDE.md#repeated-rows).

## Rendering boundaries

- **Typography.** `Text::at` creates a layout job with a variable weight axis, row limit, ellipsis and alignment. The renderer uses the selected family and its fallback chain.
- **Color.** The theme supplies colors at paint time. Passing a color explicitly takes precedence. The QR painter uses the original light and dark constants to preserve contrast.
- **Geometry.** Reusable controls accept rectangles or anchors. The transfer screens share a fixed 392-point square inside the original 440 × 692 frame. A host with flexible panels can use the primitives directly.
- **Motion.** egui stores interpolation state. `Motion` supplies timings. The waiting indicator samples time and requests a redraw after 16 ms while its pulse is active. The progress helper has one shared animation ID per context.
- **Data.** A `Qr` owns its original string and encoded cells. The host can cache it until the string changes. PIN input, link generation, validation and any data transfer belong to the host.
