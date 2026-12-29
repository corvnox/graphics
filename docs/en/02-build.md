# Build and test

## Toolchain and edition

- Toolchain `1.100.0` pinned in `rust-toolchain.toml` (`rustfmt`, `clippy`,
  minimal profile).
- Edition 2024; MSRV `rust-version = "1.100"`; package `corvnox-graphics` v0.1.0.
- `src/lib.rs` carries `#![no_std]`, `#![forbid(unsafe_code)]`,
  `#![warn(missing_docs)]` and `extern crate alloc`.
- No dependencies in `Cargo.toml` (no crates.io, no git, no path crates).
  `Cargo.lock` is committed at the repository root.
- `deny.toml` allows only `GPL-3.0-or-later`, ignores private workspace crates,
  denies multiple versions and yanked advisories.

## Layout

- `src/lib.rs` only wires modules and re-exports. Small decoders stay flat
  (`base64.rs`, `error.rs`, `iterm2.rs`, `png.rs`, `sixel.rs`, `types.rs`,
  `zlib.rs`); `kitty/` and `store/` are RFMT responsibility folders with
  wiring-only `mod.rs` and sibling files <=~250 lines.
- `tests/` has nine integration files: `base.rs`, `png.rs`, `sixel.rs`,
  `kitty.rs`, `kitty_animation.rs`, `kitty_placements.rs`, `iterm2.rs`,
  `store.rs`, `zlib.rs`.
- `docs/` holds bilingual EN/ES docs plus `docs/README.md`.

## Commands

From the repository root:

```sh
cargo build
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test
```

## CI

`.github/workflows/ci.yml` runs on pushes to `main` and pull requests with
`contents: read` on `ubuntu-latest`. Checkout and `dtolnay/rust-toolchain`
actions are pinned by commit SHA; it installs Rust 1.100.0 with `rustfmt` and
`clippy` and runs format check, clippy `-D warnings` and `cargo test`.
`deny.toml` is not wired into CI.

## Tests

Integration tests import through `corvnox_graphics` and use deterministic
in-memory fixtures (no network, filesystem, clocks or external crates). They
cover: `GraphicsError`, `Limits` defaults and `RgbaImage` validation; Base64
valid/invalid/padding/limits; zlib stored/fixed/dynamic/empty blocks, bad
headers/Adler-32, truncation/trailing bytes, output limits, hostile streams and
bit-flip mutation fuzzing; PNG color types, 8/16-bit, filters, multiple `IDAT`,
CRC, quotas, invalid headers/palette/tRNS/IDAT, truncation and byte mutation;
sixel palette, repeats, raster clipping, CR/LF, transparency, limits and
malformed input; Kitty transmit/place/delete/query, chunking, quiet modes,
errors and leading `G`; Kitty animation frames/control/compose/tick/frame
selection, relative placements/cycles/depth/cascade, delete selectors,
placeholder metadata and file/temp/shm rejection; iTerm2 single/chunked,
dimensions, `inline=0`, limits and non-PNG rejection; store placement, quotas,
LRU eviction, replacement, clear and hostile-payload non-panicking. Inline
unit tests live in `base64.rs`, `error.rs` and `types.rs`.

## License headers

Every source and test file starts with
`// SPDX-License-Identifier: GPL-3.0-or-later`. `LICENSE` is the full GNU GPL v3
text; `NOTICE` states the GPL-3.0-or-later grant. Documentation is CC-BY-SA-4.0
unless stated otherwise.
