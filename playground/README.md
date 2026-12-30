# Playground

[Live page](https://0xdeadca7.github.io/Bitrix-UI/) · [Bitrix UI](../README.md)

A static page that runs the library in the browser. `src/lib.rs` draws the components, `site/` holds the page around them.

The landing page combines the new components into a responsive [team directory](src/directory.rs). Click a column to sort, Shift-click another for a tie-breaker, or filter by name, role and favorites. The avatar page accepts a local image for the lifetime of the preview. Rendering stays in the browser.

Sound and data, Input, Catalog and Blocks hold the widgets that share `WidgetStyle`. [src/showcase.rs](src/showcase.rs) draws them.

Under Sharing, open PIN pad, PIN input or Numeric keypad to try the reusable widgets. The Pairing example uses the default `PinPad` from Bitrix Shift. Enter sample digits only. Completion and cancellation update the gallery status locally.

## Run locally

Install the build tools once. The wasm-bindgen version has to match the one in `Cargo.toml`.

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.131 --locked
```

From this folder, build the page and serve it.

```sh
cargo build --release --locked --target wasm32-unknown-unknown
wasm-bindgen --target web --no-typescript --remove-name-section --out-dir site/pkg --out-name bitrix target/wasm32-unknown-unknown/release/bitrix_ui_playground.wasm
python -m http.server 8000 --directory site
```

Open <http://localhost:8000>.

## Deploy

Pushes to `main` build and deploy the page with [pages.yml](../.github/workflows/pages.yml). In a fork, first set **Settings → Pages → Source** to **GitHub Actions**.

## Offline build

After running wasm-bindgen, run `python offline.py ../Bitrix-UI.html` from this folder. Open the resulting file directly in a modern WebGL browser. The file embeds the Rust module, JS bindings, styles, fonts, mark and licenses. Links to GitHub require a connection. Use sample values only, as the preview, properties and generated snippets share the same data.
