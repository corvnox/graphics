# corvnox-graphics specification
## Responsibilities

Convert terminal graphics payloads into validated RGBA8 images, frames and
grid placements under strict quotas. `#![no_std]` + `alloc`, forbids `unsafe`;
no rendering, windowing, OS, filesystem, shared memory, network or state mutation.
## Module layout (RFMT)

`src/lib.rs` and every `mod.rs` are wiring and explicit re-exports only.
| Path | Responsibility |
|---|---|
| `src/error.rs`, `types.rs` | `GraphicsError`, `Limits`, `RgbaImage` |
| `src/base64.rs`, `zlib.rs`, `png.rs` | Bounded Base64, inflate, PNG decoders |
| `src/sixel.rs`, `iterm2.rs` | Sixel DCS and iTerm2 OSC 1337 decoders |
| `src/kitty/` | `decoder`, `control`, `keys`, `replies`, `transmit`, `place`, `delete`, `query`, `animation`, `types` |
| `src/store/` | `state`, `types`, `routing`, `kitty_actions`, `images`, `placements`, `geometry`, `delete`, `animation`, `frame_store`, `compose`, `frames`, `replies` |
## Public API

- `Limits { max_image_bytes, max_dimension, max_images, max_placements,
  max_payload_bytes }`: default 64 MiB, 8192 px, 256 images, 1024 placements,
  16 MiB payload. `AnimationLimits` defaults: 256 frames, 4096 total frames,
  64 MiB animation bytes, 600000 ms duration, 60000 ms gap, depth 32.
  `RgbaImage::new`; `GraphicsError`.
- `decode_base64`, `inflate_zlib`, `decode_png`, `decode_sixel`; `KittyDecoder::{new, reset, handle(payload, &Limits, cw, ch) -> KittyOutcome}`;
  `KittyOutcome { actions, replies, changed, options }`; `KittyAction::{Transmit,
  Place, Delete, Query, Frame, ControlAnimation, Compose}`; `KittyPlacement`,
  `KittyPlacementOptions` (`U/C/P/Q/H/V/w/h/N`), `KittyFrame`,
  `KittyAnimationControl`, `KittyCompose`, `KittyDelete`.
- `Iterm2Decoder::{new, reset, handle}`; `Iterm2Action::{Display, Ignore}`.
- `GraphicsStore::{new, limits, animation_limits, set_animation_limits,
  set_cell_size, handle, image, current_frame, image_frame, placements,
  placement_meta, image_count, placement_count, total_image_bytes,
  total_frame_count, total_animation_bytes, animation_state,
  current_frame_number, animation_frame_count, tick_ms, advance_animation,
  scroll, clear, last_error}`; `GraphicsPayload::{Iterm2, Sixel, Kitty}`;
  `GraphicsOutcome { changed, replies }`; `Placement { id, image_id, row, col,
  rows, cols, x_offset, y_offset, z }`; `PlacementMeta { unicode_placeholder,
  no_cursor_move, parent, h_offset, v_offset, source_x, source_y, source_width,
  source_height, transient }`; `AnimationState`.
## Decoder rules

- Base64 ignores ASCII whitespace, requires length % 4 == 0, at most two `=`,
  zero unused bits, checks `max_output` before allocation. zlib checks method,
  window, FCHK, rejects dictionaries and trailing bytes.
- PNG: non-interlaced, 8/16-bit types 0/2/4/6 and 8-bit type 3, IHDR first,
  IEND last, PLTE/tRNS ordering, CRC-32, filters 0-4, limits from IHDR.
- Sixel: `#Pc`, RGB registers, raster attributes, `!n` capped, `$`, `-`, `P2`
  transparency; validates under a work budget before painting.
- Kitty accepts optional leading `G`; actions `t/T/p/d/q/f/a/c`; medium `d`
  only (`f`/`t`/`s` -> `EBADF` before data handling; no I/O); formats 24/32/100;
  `o=z`; chunking `m=1..0` keyed by image id including `a=f` continuation
  markers; quiet `q=0/1/2`; replies `ESC_G i=..;OK` / `E<code>:<msg>`; unknown
  keys ignored; malformed data bounded.
- Kitty placement keys: `i/p/c/r/x/y/X/Y/z/C/U/P/Q/H/V/w/h/N`; `U=1` cannot be
  relative (`EINVAL`). Delete selectors: `a/A` placements/all, `i/I` image or
  image+placement (global placement id), `p/P` legacy placement id when `p` is
  present else 1-based cell x/y, `c/C` cursor, `q/Q` cell+z, `x/X` column (1-based),
  `y/Y` row (1-based), `r/R` image range, `f/F` frames; `d=z` remains `Ignore` for
  compatibility; unsupported selectors are `Ignore`.
- Kitty animation: `a=f` frame (`r` edit target, `c` base frame, `x/y/s/v`
  rectangle, `X=1` overwrite, `Y` 0xRRGGBBAA background, `z` gap, `N` transient);
  `a=a` control (`s` 1 stop/2 loading/3 run, `r`+`z` gap, `c` current frame,
  `v` loops: 1 infinite, v>1 loops v-1 times); `a=c` compose (`r` source,
  `c` destination, `x/y/X/Y/w/h/C`). iTerm2: PNG only, `File`/`FilePart`/
  `FileEnd`, `inline=0` -> `Ignore`.
## Store rules

- Routing records failures in `last_error` and never panics. Cell size default
  8x16; zero clamps to 1; omitted spans use `ceil(pixels / cell)`, minimum 1.
- Images use requested non-zero id or first free id; replacement frees old
  bytes/frames while keeping placements; LRU (least recent, lowest id) evicts
  images and placements on image/byte/frame-count quotas.
- Frames: frame 1 is root; new frames get sequential numbers, default gap
  40ms (zero ignored), negative gap is gapless; per-image frames, total frames,
  non-root animation bytes, per-gap and total duration quotas reject `ENOSPC`.
  Frame/compose bounds reject `EINVAL`; missing images/frames `ENOENT`;
  same-frame overlapping compose `EINVAL`.
- Animation is deterministic, no clock: `tick_ms(elapsed_ms)` advances running
  animations with bounded transitions per image and returns true when the
  visible frame changed; `image(id)` returns current/first frame and counts as
  a use; `current_frame(id)` is read-only; `image_frame(id, time_ms)` is a pure
  gap-cycle selection from frame 1. Loading stops at the last frame; normal
  mode loops; stopping resets loops.
- Placements replace same id or evict oldest at quota. Relative placements
  validate parent (`ENOPARENT`), cycles (`ECYCLE`) and depth (`ETOODEEP`),
  derive row/col as parent + V/H regardless of cursor, shift with `scroll`, and
  cascade-delete with parent/image. Delete selectors intersect cells, columns,
  rows; range removes images; frame delete keeps root and placements.
- `placement_meta(id)` exposes placeholder/cursor/source/relative flags;
  `U+10EEEE` cell-grid rendering belongs to the renderer/host. Read-only
  accessors expose frame/time/state/byte/frame counts. `clear` drops images,
  frames, placements, metadata, counts, LRU tick and pending decoder state
  while keeping limits, animation limits and cell size.
## Non-goals and planned

No rendering, compositing, windowing or GPU; no cell-grid placeholder rendering
or animation clock; no filesystem/shared-memory transfer (`t=f/t=t/t=s` return
`EBADF`; host may load out-of-band with consent); no non-PNG iTerm2 formats; no
external or `corvnox-*` dependencies. Planned: RFMT split of remaining large
decoders (`png`, `zlib`, `sixel`, `iterm2`), fuzz targets and benchmarks.
