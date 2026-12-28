# Contributing to bitrix-ui

[Overview](README.md) · [Architecture](ARCHITECTURE.md) · [Integration guide](GUIDE.md)

## Local workflow

Use stable Rust with Edition 2024 support. Run the following in the library checkout.

```sh
git switch -c feature/short-description
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo doc --locked --no-deps
```

Open `target/doc/bitrix_ui/index.html` under the active Cargo target directory. `cargo test` also compiles the examples in [GUIDE.md](GUIDE.md). When you change a widget, check it in the [playground](playground/README.md). The integration tests exercise keyboard focus, pointer input, curves, font coverage and narrow layouts. Run the playground checks with `cargo clippy --locked --manifest-path playground/Cargo.toml --target wasm32-unknown-unknown -- -D warnings`.

## Review checklist

- Keep application-specific strings, settings and network code in the host. Pass translated labels and state into new controls.
- Preserve the original appearance for callers using defaults. Add a focused test for a new style option or behavior.
- Provide accessible roles and names. Check mouse clicks, Tab traversal, keyboard activation, disabled states and visible focus.
- Check repeated controls and changing labels for ID collisions. Draw custom animation frames with stable IDs. Test zero duration and avoid requesting continuous repaints for static content.
- For changes to text or geometry, inspect a narrow panel and the original 440 × 692 frame. Include long labels and both Latin and Cyrillic samples.
- For QR changes, render and decode a dense code. Encoding alone cannot establish that the rounded modules remain readable.

## Verify the host integration

Bitrix carries a Git subtree copy at `crates/bitrix-ui`. A commit in the standalone library reaches the host after the subtree is updated. With adjacent checkouts, run the following from the Bitrix repository on a clean integration branch after merging the library change to its local main.

```sh
git subtree pull --prefix=crates/bitrix-ui ../bitrix-ui main -m "Update bitrix-ui"
cargo test --locked --bin bitrix other_screens
```

For visual changes set `BITRIX_SHOTS` to a separate local folder for each run. Compare the same screen with the same renderer, scale and locale. Keep screenshots containing personal paths, real links or credentials out of commits. Record the tested host and library revisions in the review notes.
