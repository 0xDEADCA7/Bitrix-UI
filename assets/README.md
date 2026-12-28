# Bundled assets

The library loads local bytes. It makes no requests at runtime. The host can keep its own fallback fonts with `register_fonts`.

## Type

| Family | Upstream | License | Weight |
| --- | --- | --- | --- |
| Geist | [shadcn-egui-font-geist](https://crates.io/crates/shadcn-egui-font-geist) | [OFL](Geist-OFL.txt) | variable |
| Manrope | [Google Fonts](https://github.com/google/fonts/tree/main/ofl/manrope) | [OFL](Manrope-OFL.txt) | 200–800 |
| Onest | [Google Fonts](https://github.com/google/fonts/tree/main/ofl/onest) | [OFL](Onest-OFL.txt) | 100–900 |
| JetBrains Mono | [Google Fonts](https://github.com/google/fonts/tree/main/ofl/jetbrainsmono) | [OFL](JetBrainsMono-OFL.txt) | 100–800 |

The three TTF files are the upright variable fonts. The app supplies Geist through the existing Cargo dependency.

## Icons

[Tabler Icons Webfont 3.34.1](https://www.npmjs.com/package/@tabler/icons-webfont/v/3.34.1) ([MIT](Tabler-MIT.txt)) and [Phosphor Web 2.1.1](https://www.npmjs.com/package/@phosphor-icons/web/v/2.1.1) ([MIT](Phosphor-MIT.txt)) are bundled as subsets. The original Bitrix vector paths remain the default. Keep the notices when redistributing the files.

The two fonts contain the following glyphs in order from U+E000 through U+E010. These positions match the discriminants in `src/icons.rs`. The first five symbols are visual equivalents for application-specific concepts.

| Bitrix | Tabler | Phosphor Fill |
| --- | --- | --- |
| P2p | link | link |
| Lan | sitemap | tree-structure |
| Torrent | grid-dots | squares-four |
| Tor | circles | circles-three |
| Ngrok | route | path |
| Plus | plus | plus |
| Close | x | x |
| Minimize | minus | minus |
| Settings | adjustments | sliders-horizontal |
| Copy | copy | copy |
| Check | check | check-fat |
| Back | chevron-left | caret-left |
| Image | photo | image |
| Paste | clipboard | clipboard |
| Folder | folder | folder |
| People | users | users |
| Lock | lock | lock |

To update a pack, resolve these names in the matching package CSS, subset the TTF with fontTools, remap each Unicode cmap in the order above and set each horizontal left bearing to the glyph's xMin. Check the centering at 16 and 96 points and run the font coverage test.
