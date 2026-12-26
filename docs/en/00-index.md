# corvnox-graphics — overview

Local, bounded image protocol library for Corvnox Terminal. It decodes terminal
graphics payloads into RGBA8 images and placements with quotas, without OS,
filesystem, network or renderer dependencies.

## Layout

- `src/base64.rs` — strict bounded Base64.
- `src/zlib.rs` — local zlib/DEFLATE (stored, fixed, dynamic Huffman, Adler-32).
- `src/png.rs` — local PNG decoder (CRC32, color types 0/2/3/4/6, 8/16-bit,
  filters 0–4, bounds before allocation).
- `src/sixel.rs` — DCS Sixel decoder (colors, raster attributes, repeats, CR/LF).
- `src/kitty.rs` — Kitty graphics APC parser (`a=t/T/p/d/q`, RGB/RGBA/PNG,
  `o=z`, chunking, placements, query replies).
- `src/iterm2.rs` — OSC 1337 `File`/`FilePart`/`FileEnd` inline images.
- `src/store.rs` — `GraphicsStore` image store, placements, LRU quotas.

## Public API

- `Limits`, `RgbaImage`, `GraphicsError`, `GraphicsPayload`, `GraphicsOutcome`,
  `GraphicsStore`, `Placement`.
- `decode_base64`, `inflate_zlib`, `decode_png`, `decode_sixel`.
- `KittyDecoder`, `Iterm2Decoder` for streaming/chunked payloads.

`GraphicsStore::handle` accepts payloads forwarded by the kernel
(`CoreEvent::Graphics`), enforces default quotas (64 MiB images, 8192 px
dimension, 256 images, 1024 placements, 16 MiB payload) and records errors in
`last_error` without panicking. `set_cell_size` drives cell-to-pixel
placement sizing.

## Boundaries

- No renderer, window, OS, filesystem or network access; no external crates.
- File transmission types (`t=f`) and non-PNG iTerm2 formats are rejected
  locally; hosts may add out-of-band local file loading with consent.
- Hostile inputs are bounded; animation frames are not yet scheduled.

## Build and test

```sh
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test
```

See the repository [README](../../README.md) and the `window` docs for host
integration (`ImageLayer` compositing and PTY reply routing).
