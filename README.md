# corvnox-graphics

Local, bounded terminal graphics protocol library for Corvnox Terminal.
Decodes Sixel, Kitty graphics (APC G), iTerm2 OSC 1337 and PNG payloads into
RGBA8 images and placements with explicit quotas. `#![no_std]` + `alloc`,
`#![forbid(unsafe_code)]`, zero external dependencies and no OS/filesystem/
network/renderer coupling.

## Features

- Local Base64, zlib/DEFLATE (stored, fixed, dynamic Huffman, Adler-32) and PNG
  (CRC32, gray/RGB/palette/gray+alpha/RGBA, 8/16-bit, filters 0–4).
- Sixel DCS decoder with color registers, raster attributes, `!n` repeats.
- Kitty graphics: transmit/display/place/delete/query, direct transmission,
  RGB/RGBA/PNG, zlib compression, chunked transfers, placements and replies.
- iTerm2 OSC 1337 `File`/`FilePart`/`FileEnd` PNG images with dimension args.
- `GraphicsStore`: LRU image/byte/count quotas, placement quota, bounded chunk
  state, automatic ids, non-panicking hostile input handling.

## Usage

```rust
use corvnox_graphics::{GraphicsPayload, GraphicsStore, Limits};

let mut store = GraphicsStore::new(Limits::default());
store.set_cell_size(8, 16);
let outcome = store.handle(GraphicsPayload::Iterm2 {
    payload: b"File=inline=1:<base64-png>",
    row: 0,
    col: 0,
});
assert!(outcome.changed || !outcome.replies.is_empty());
```

The `window` host maps `corvnox_kernel::GraphicsEvent` payloads into
`GraphicsStore::handle` and converts placements into `corvnox_render::ImageLayer`
RGBA overlays under terminal text.

## Build and test

```sh
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test
```

## Documentation

[`docs/README.md`](docs/README.md): [English](docs/en/00-index.md) ·
[Español](docs/es/00-index.md).

## License

Code: GPL-3.0-or-later (`LICENSE`, `NOTICE`). Documentation: CC-BY-SA-4.0
unless a file states otherwise.
