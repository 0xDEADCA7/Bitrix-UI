# How Bitrix UI is designed

[Gallery and build](playground/README.md) · [Rust examples](GUIDE.md#9-compose-native-egui-widgets) · [Team screen](playground/src/directory.rs)

## Default look

The reference for the standard theme is the [original version 97f5e80](https://github.com/0xDEADCA7/Bitrix-UI/tree/97f5e80). Background `#0a0a0a`, surface `#161616`, raised element `#262626`, main text `#f4f4f4`, secondary text `#9a9a9a`. The error color `#ff8a75` and the contrast of the QR code are preserved. Transitions use the egui animation functions by default. Hover takes 120 ms, a toggle 140 ms, a progress update 250 ms.

`Tabs` and the `choice` switch share sizes and text drawing. At a height of 38 points the outer radius is 14 points, the inner radius 11 and the padding 3. The label on a light segment is dark. The focus ring appears during keyboard navigation. A check in the [widget tests](tests/collections.rs) compares the drawing commands of both states with `choice`.

| What to change | Setting |
| --- | --- |
| Colors of avatars, statuses and favorites | `DetailPalette::Colorful.install(ctx)`. To return to the original look, call `DetailPalette::Bitrix.install(ctx)` |
| One avatar | `Avatar::colors`, `radius`, `indicator`, `illustration` or `image`. Custom colors take priority |
| One star | `Favorite::color` |
| Underlined tabs | `Tabs::new(...).variant(TabVariant::Underline)` |
| The look of a group | `Tokens::scope` sets local sizes and colors |
| The menu arrow animation | `DropdownStyle::show_with_chevron` with the last argument `true` |
| Speed and curves of transitions | `Theme::motion` and `Effects`. To turn off motion, set `Motion::OFF` |

## What to keep in the app

The app window owns the data. For a directory these are records with stable keys, the search text, the selected tab, the list of favorites, the sort order and the page. A temporary widget borrows the value it needs for one frame. The app can change the same value from a menu, with a hotkey or after a network request.

| Layer | Task | Where to change it |
| --- | --- | --- |
| Data model | Sort order and page range, without calls to egui | [data.rs](src/data.rs) |
| Look | Colors and sizes in the current part of the window | [tokens.rs](src/tokens.rs) |
| Controls | Fields, toggle filters, search, favorites | [fields.rs](src/widgets/fields.rs) |
| Data display | Portraits, statuses, lists, pages and tables | [avatar.rs](src/widgets/avatar.rs), [collection.rs](src/widgets/collection.rs), [table.rs](src/widgets/table.rs) |
| Navigation | Tab selection, keyboard and an animated indicator | [tabs.rs](src/widgets/tabs.rs) |
| App example | A set of records, filters and comparison rules | [directory.rs](playground/src/directory.rs) |

## The ideas behind the code

- In [egui Widget](https://docs.rs/egui/latest/egui/widgets/trait.Widget.html) a component is created to draw one frame. The new elements work with `ui.add`, `ui.place`, `ui.horizontal` and `ui.add_enabled`. For the form that already existed, `Field` calls the drawing code of `Control` and the buttons. The earlier functions with coordinates are still available.
- In [iced Catalog](https://docs.rs/iced/latest/iced/widget/button/trait.Catalog.html) the choice of look depends on the theme and the widget state. In Bitrix UI `Tokens::current(ui)` gives ready colors and sizes, and `Tokens::scope` passes them to nested widgets through the egui stack. For example, rows in a table can be made more compact while the form fields next to it stay large. The shared theme and the neighboring panels do not change.
- In [TanStack Table](https://tanstack.com/table/v8/docs/guide/sorting) the sort state can be kept apart from the code that processes the records. Here `Sort<K>` accepts typed column keys, and the comparison function knows the row type. The same header works with local data and with server results. For sorting on the server, pass `sort.columns()` to the request handler, then pass the received rows directly to `Table::body`.
- [Radix Avatar](https://www.radix-ui.com/primitives/docs/components/avatar) provides a fallback for the picture, and [Radix Tabs](https://www.radix-ui.com/primitives/docs/components/tabs) separates the tab selection from its content. In Bitrix UI the texture stays in the app. The library needs no HTTP client to load it. The tab selection is stored in a value of type `K`. The app draws the panel, so it can contain any UI.
- Keyboard behavior is based on the [WAI-ARIA Tabs Pattern](https://www.w3.org/WAI/ARIA/apg/patterns/tabs/). A group takes a single Tab stop. The arrows move the focus and skip disabled elements. Home and End select the ends. The `manual(true)` mode delays activation until Enter or Space. It is useful when a switch starts an expensive operation.

## Data and performance

1. Keep a stable key for every record. In a real app a user identifier is suitable. The demo stores an unchanging array and passes the original index. The position after sorting is not suitable for this.
2. Handle changes of the tab, the query and the header. When a filter changes, call `page.reset()`. For several sort keys, use Shift and a click on the header. A second click changes the direction, a third one removes the sorting.
3. For local processing `Sort::rows` first filters, then sorts references in a stable way. The original collection is kept. The memory used by the result is proportional to the number of matches. In a large collection, store the indices of the matches and recalculate them only when the data, the filter or the sorting changes.
4. For pages, apply `Page::slice` to the sorted records. For continuous scrolling, pass all of them to `VirtualList` or `Table::body`. Both use [ScrollArea::show_rows](https://docs.rs/egui/latest/egui/containers/scroll_area/struct.ScrollArea.html#method.show_rows). Only the visible part of the list is drawn, with a small margin. The row height is fixed, and the content of a cell is clipped at its border.

Virtualization saves drawing time. It does not reduce the number of comparisons during sorting. The text columns in the example are compared in the Rust order. If you need the alphabetical order of a particular language, pass a suitable comparator.

## How to check

Open Team directory in the gallery. Select a few stars, sort by Role and add Member with Shift held down. Then open Starred. The same people are still the favorites. Type a name that does not exist and reset the filter. Switch Compact rows and Loading state. In the Avatar section you can choose a local picture and remove it. The picture stays in the memory of the browser tab until a reset or a move to another page.

The [collection tests](tests/collections.rs) reproduce the main scenarios in egui without creating a window. They also check that equal values keep their order, Cyrillic and composite characters, nested settings, a wrong page number and the number of draw calls for 10,000 records.
