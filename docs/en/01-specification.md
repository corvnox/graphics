# corvnox-graphics specification

## Responsibilities

Convert terminal graphics payloads into validated RGBA8 images and grid
placements under strict resource quotas. The crate is `#![no_std]` with
`alloc`, forbids `unsafe`, and performs no rendering, windowing, OS,
filesystem, network or terminal-state mutation.

## Module layout (RFMT)

`src/lib.rs` is wiring and explicit re-exports only; each other file is one
cohesive responsibility at the crate root (flat single-file responsibilities).

| Path | Responsibility |
|---|---|
| `src/error.rs` | `GraphicsError` message type (`Display`, `Error`, `From`) |
| `src/types.rs` | `Limits` quota struct and checked `RgbaImage` |
| `src/base64.rs` | Strict bounded Base64 decoder |
| `src/zlib.rs` | Bounded RFC 1950/1951 inflater (stored/fixed/dynamic) |
| `src/png.rs` | Bounded PNG decoder (CRC-32, chunks, filters, `tRNS`) |
| `src/sixel.rs` | Bounded DECSIXEL DCS decoder |
| `src/kitty.rs` | Bounded Kitty graphics APC decoder and replies |
| `src/iterm2.rs` | Bounded iTerm2 OSC 1337 inline image decoder |
| `src/store.rs` | `GraphicsStore`: images, placements, quotas, routing |

## Public API

- `Limits { max_image_bytes, max_dimension, max_images, max_placements,
  max_payload_bytes }`; `Default` = 64 MiB, 8192 px, 256 images, 1024
  placements, 16 MiB payload.
- `RgbaImage { width: u32, height: u32, pixels: Vec<u8> }`;
  `new(width, height, pixels)` requires non-zero dimensions and exact
  `width * height * 4` length with checked overflow.
- `GraphicsError::new(message)`, `message()`; `Display`, `Error`, `From<&str>`,
  `From<String>`.
- `decode_base64(input, max_output)`;
  `inflate_zlib(input, max_output) -> Result<Vec<u8>, GraphicsError>`.
- `decode_png(input, &Limits) -> Result<RgbaImage, GraphicsError>`;
  `decode_sixel(params: [u32; 3], payload, &Limits) -> Result<RgbaImage,
  GraphicsError>`.
- `KittyDecoder::{new, reset, handle(payload, &Limits, cell_width,
  cell_height) -> KittyOutcome}`; `KittyOutcome { actions, replies, changed }`;
  `KittyAction::{Transmit, Place, Delete, Query}`; `KittyDelete`;
  `KittyPlacement { id, cols, rows, x, y, x_pixel, y_pixel, z }`.
- `Iterm2Decoder::{new, reset, handle(payload, &Limits, cell_width,
  cell_height) -> Result<Option<Iterm2Action>, GraphicsError>}`;
  `Iterm2Action::{Display { image, cols, rows }, Ignore}`.
- `GraphicsStore::{new, limits, set_cell_size, handle, image, placements,
  image_count, placement_count, total_image_bytes, clear, last_error}`;
  `GraphicsPayload::{Iterm2, Sixel, Kitty}`; `GraphicsOutcome { changed,
  replies }`; `Placement { id, image_id, row, col, rows, cols, x_offset,
  y_offset, z }`.

## Decoder rules

- Base64 ignores ASCII whitespace, requires length multiple of four, at most two
  trailing `=`, zero unused bits, and checks `max_output` before allocation.
- zlib checks method, window, FCHK and rejects preset dictionaries; top-level
  `inflate_zlib` rejects trailing bytes and verifies Adler-32.
- PNG: non-interlaced, 8/16-bit for types 0/2/4/6 and 8-bit for type 3; `IHDR`
  first, `IEND` last, `PLTE`/`tRNS` ordering enforced, unknown critical chunks
  rejected, consecutive `IDAT` concatenated, filters 0-4 applied, 16-bit keeps
  the MSB, `tRNS` uses full samples; limits checked from `IHDR` before allocation.
- Sixel supports `#Pc`/`#Pc;2;r;g;b` (0..=100 scaled to 0..=255, 1024
  registers), raster `"Pan;Pad;Ph;Pv`, `!n`, `$`, `-`; `P2 == 1` is transparent,
  otherwise unpainted pixels use register 0; it validates then paints under a
  work budget.
- Kitty accepts an optional leading `G`, actions `t/T/p/d/q`, medium `d`,
  formats 24/32/100, `o=z`, chunking `m=1..0` keyed by image id, quiet modes
  `q=0/1/2`, and emits `ESC_G i=..;OK` / `E<code>:<msg>` replies. Unknown keys
  are ignored; unsupported media (`t=f`), format, compression or action return
  `EBADF`/`EINVAL`/`ENOSPC`.
- iTerm2 handles `File=`, `FilePart=`, `FileEnd`, `FileEnd=`; PNG only (name
  extension and signature checked); `inline=0` yields `Ignore`; dimensions accept
  `auto`, cells `N`, pixels `Npx` and percentages (treated as auto); chunk state
  is bounded by the payload quota.

## Store rules

- `handle` routes payloads, records failures in `last_error` and never panics;
  Kitty actions mutate state, iTerm2 and sixel images are placed at `(row, col)`.
- Default cell size is 8x16; `set_cell_size` clamps zero to 1. Omitted cell spans
  are `ceil(pixels / cell)`, minimum 1.
- Images use the requested non-zero id or the first free id; replacing an image
  frees its old bytes; LRU eviction removes the least-recently-used image and
  its placements when image, byte or count quotas are exceeded.
- Placements replace the same placement id or evict the oldest at the quota;
  rows/cols are at least 1 and cursor coordinates clamp to `i32::MAX`.
- `image(id)` counts as a use; `clear` drops images, placements, byte count, LRU
  tick, pending decoder state and `last_error`, keeping limits and cell size.

## Non-goals and planned

No rendering, compositing, windowing or GPU; no animation scheduling; no local
file transmission (`t=f` is rejected, hosts may load out-of-band with consent);
no non-PNG iTerm2 formats; no external or `corvnox-*` dependencies. Planned:
split `kitty.rs`, `png.rs`, `zlib.rs`, `sixel.rs`, `iterm2.rs` and `store.rs`
into RFMT responsibility folders as they grow.
