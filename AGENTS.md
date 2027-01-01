# Instructions for AI agents

Before any work on the interface, read [DESIGN_SYSTEM.md](DESIGN_SYSTEM.md) and follow it exactly. It has the tokens, component sizes and states, allowed values, the window frame and a checklist.

## An app built with this library

- Build screens from ready components with the default style.
- Change sizes, colors, spacing and durations only within the "Allowed" column.
- The app passes the data, the layout is free, use [Bitrix Shift](https://github.com/0xDEADCA7/Bitrix-Shift) as a guide.
- Setup and examples: [GUIDE.md](GUIDE.md).

## A change in the library itself

- Add a new component by following [section 9](DESIGN_SYSTEM.md#9-how-to-add-a-component).
- Do not change the look and behavior of old components. Only extend the public API.
- Code must be easy to read. Do not use `unsafe`, unnamed numbers or `allow` instead of a fix.
- Prove a speedup with measurements before and after:
  - Run `cargo bench --bench widgets --locked > run.csv` on the parent commit and on the change, on the same machine.
  - Compare the medians. A difference within the larger IQR of the two is noise.
  - Revert the change if any metric gets worse by more than 5%.
  - Save both runs in [benches/results](benches/results).
- Project structure: [ARCHITECTURE.md](ARCHITECTURE.md), workflow: [CONTRIBUTING.md](CONTRIBUTING.md).

```sh
cargo fmt --check
cargo build --locked --all-targets
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo run --example demo
```
