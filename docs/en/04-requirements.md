# corvnox-graphics — requirements

## Functional

- Decode Base64, zlib/DEFLATE, PNG, Sixel, Kitty graphics and iTerm2 OSC 1337
  payloads into validated `RgbaImage` values without external crates, OS,
  filesystem, shared memory, network or renderer access.
- Kitty actions `a=t/T/p/d/q/f/a/c`; medium `d` only (`t=f/t=t/s` reject with
  `EBADF`); formats `24`, `32`, `100`; `o=z`; chunked `m=1..0` including `a=f`
  continuation markers; quiet `q=0/1/2`; framed `OK`/`E<code>:<msg>` replies.
- Kitty placement options `p`, `c/r`, `x/y/X/Y`, `z`, `w/h`, `C=1`, `U=1`,
  relative `P/Q/H/V`; delete selectors `a/A`, `i/I`, `p/P` (legacy placement
  id or cell x/y), `c/C` cursor, `q/Q` cell+z, `x/X` column, `y/Y` row, `r/R`
  image range, `f/F` frames; `d=z` ignored for compatibility.
- Kitty animation: frames `a=f` (raw RGB/RGBA/PNG, zlib, chunked; edit target
  `r`, base `c`, rectangle `x/y/s/v`, `X=1` overwrite, `Y` background, `z`
  gap, `N` transient); control `a=a` (`s` state, `r`+`z` gap, `c` current,
  `v` loops); compose `a=c` (`r/c/x/y/X/Y/w/h/C`).
- iTerm2 `File=`, `FilePart=`, `FileEnd` PNG with `auto`/cells/`Npx`/percent
  dimensions; `inline=0` -> `Ignore`; non-PNG rejected.
- Sixel color registers, raster attributes, repeats, CR/LF and `P2`
  transparency; validate dimensions before allocating.
- `GraphicsStore`: route payloads, requested/automatic ids, placements,
  relative resolution with parent/cycle/depth validation and cascade delete,
  LRU image/byte/count/frame quotas, animation frame/byte/duration/gap quotas,
  deterministic `tick_ms`/`advance_animation` and pure `image_frame`, delete
  selectors, `last_error`, placement metadata accessors, `scroll`, `clear`.
- Enforce `Limits` defaults (64 MiB bytes, 8192 px, 256 images, 1024
  placements, 16 MiB payload) and `AnimationLimits` defaults (256 frames/image,
  4096 total frames, 64 MiB animation bytes, 600000 ms duration, 60000 ms gap,
  relative depth 32); reject with `GraphicsError` or bounded protocol reply.

## Non-functional

- `#![no_std]` + `alloc`, `#![forbid(unsafe_code)]`, zero external deps.
- Deterministic decoding/store behavior; no clocks, randomness, environment,
  filesystem, shared memory or network access.
- RFMT folder layout: `src/kitty/` and `src/store/` responsibilities split into
  files <=~250 lines with wiring-only `mod.rs`; remaining `png.rs`, `zlib.rs`,
  `sixel.rs`, `iterm2.rs` stay flat until split.
- Bilingual EN/ES docs at most 100 lines each with valid relative links.
- GPL-3.0-or-later with SPDX headers in source/test files; docs CC-BY-SA-4.0.

## Security

- Hostile payloads never panic: checked arithmetic, bounded slicing, quotas
  checked before allocation (`try_reserve_exact` paths) and bounded work
  budgets in decoders, x/y alpha blend, compose and `tick_ms` (<=4096
  transitions/image/call).
- PNG verifies CRC-32 and ordering; zlib checks header/backreferences/trailing
  data/Adler-32; huge dimensions, zlib bombs, chunk floods, frame floods,
  duration/gap/byte/frame quotas and over-bounds rectangles reject safely.
- Kitty/iTerm2 chunk state and pending transfers are bounded by payload/image
  quotas; store-level failures rewrite `OK` replies to protocol errors
  (`ENOSPC`, `EINVAL`, `ENOENT`, `ENOPARENT`, `ECYCLE`, `ETOODEEP`, `EBADF`)
  and record `last_error`.
- No file/shm access: Kitty `t=f`/`t=t`/`t=s` rejected with `EBADF`; iTerm2
  non-PNG rejected; filename metadata not written; out-of-band file loading is
  a host policy decision.

## Compatibility

- Edition 2024, toolchain 1.100.0 pinned, MSRV 1.100.
- `no_std + alloc` library; hosts add `std` for I/O and PTY replies.
- Pre-1.0 (`0.1.0`) public API; additive changes may occur before 1.0.
- No Corvnox dependency in this crate; host integration uses
  `corvnox_kernel::GraphicsEvent` outside the crate.

## Intentionally not implemented yet

- No rendering, compositing, alpha output surface, GPU backend, cell-grid
  Unicode placeholder (`U+10EEEE`) rendering or animation clock/pause logic.
- No Kitty file/temp/shared-memory transmission, no non-PNG iTerm2 formats, no
  non-PNG/JPEG/WebP/GIF codecs.
- No RFMT split of `png.rs`, `zlib.rs`, `sixel.rs`, `iterm2.rs`; no fuzz
  targets or checked-in benchmark harness yet.

## Testing and next steps

- Nine integration files (`base`, `png`, `zlib`, `sixel`, `kitty`,
  `kitty_animation`, `kitty_placements`, `iterm2`, `store`) plus inline unit
  tests cover decoders, animation fixtures/quota rejects, relative placement
  errors/cascade, delete selectors, placeholder metadata, media rejection, LRU
  eviction, replacement, `clear`, `scroll` and hostile inputs without panics.
- Next: split remaining large decoders per RFMT, add fuzz targets/benchmarks,
  add golden fixtures and keep the host rendering contract documented.
