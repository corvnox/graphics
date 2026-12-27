# corvnox-graphics — requirements

## Functional

- Decode Base64, zlib/DEFLATE, PNG, Sixel, Kitty graphics and iTerm2 OSC 1337
  payloads into validated `RgbaImage` values without external crates, OS,
  filesystem, network or renderer access.
- Accept optional leading `G` and actions `a=t/T/p/d/q` for Kitty; medium `d`,
  formats `24`, `32` and `100`, `o=z`, chunked transfers `m=1..0`, quiet modes
  `q=0/1/2`, delete selectors `d=a/A/i/I/p/P`, and emit framed `OK`/error replies.
- Accept iTerm2 `File=`, `FilePart=`, `FileEnd`, `FileEnd=` with PNG images and
  `auto`/cells/`Npx`/percent dimensions; treat `inline=0` as `Ignore`; reject
  non-PNG formats.
- Decode Sixel color registers, raster attributes, repeats, CR/LF and `P2`
  transparency; validate dimensions before allocating.
- `GraphicsStore`: route `GraphicsPayload`, store images with requested or
  automatic ids, add/replace/evict placements, apply LRU image/byte/count quotas,
  apply delete selectors, record failures in `last_error`, and expose image and
  placement queries.
- Enforce `Limits` defaults (64 MiB image bytes, 8192 px dimension, 256 images,
  1024 placements, 16 MiB payload) and reject over-limit input with
  `GraphicsError` or a bounded protocol error reply.

## Non-functional

- `#![no_std]` + `alloc`, `#![forbid(unsafe_code)]`, zero external dependencies.
- Deterministic decoding and store behavior; no clocks, randomness, environment,
  filesystem or network access.
- RFMT-oriented layout: wiring-only `lib.rs`, one responsibility per source
  file; large decoders remain single files for now.
- Bilingual EN/ES docs at most 100 lines each with valid relative links.
- GPL-3.0-or-later with SPDX headers in source/test files; docs CC-BY-SA-4.0.

## Security

- Hostile payloads must not panic: all parsing uses checked arithmetic and
  bounds-checked slicing; allocation is gated by `Limits` before `Vec` growth
  (including `try_reserve_exact` paths) and bounded work budgets in decoders.
- PNG verifies CRC-32 on every chunk, rejects unknown critical chunks, enforces
  chunk ordering and validates `PLTE`/`tRNS`; zlib validates headers, checks
  backreference bounds, rejects trailing data and verifies Adler-32.
- Kitty/iTerm2 chunk state and pending transfers are bounded by payload and
  image quotas; `GraphicsStore::handle` captures errors instead of panicking.
- No file access: Kitty `t=f` is rejected (`EBADF`) and iTerm2 non-PNG is
  rejected; out-of-band file loading is a host/host-policy decision.

## Compatibility

- Edition 2024, toolchain 1.100.0 pinned, MSRV 1.100; Rust 1.100 features such
  as `Option::is_none_or`, `as_chunks` and `div_ceil`.
- `no_std + alloc` library; host applications add `std` for I/O and PTY replies.
- Pre-1.0 (`0.1.0`) public API; breaking changes may occur before 1.0.
- Uses `corvnox_kernel::GraphicsEvent` only in host integration outside this
  crate; the crate itself has no Corvnox dependency.

## Intentionally not implemented yet

- No rendering, compositing, alpha blending, surface output or GPU backend.
- No animation frame scheduling or timing; Kitty animation frames are handled
  only as transmitted images/placements.
- No Kitty file transmission (`t=f`), shared-memory transmission, non-PNG raw
  iTerm2 formats, or non-PNG image codecs.
- No RFMT folder split of `kitty.rs`, `png.rs`, `zlib.rs`, `sixel.rs`,
  `iterm2.rs`, `store.rs`; no benchmarks or fuzz targets yet (mutation tests are
  in-process).

## Testing and next steps

- Seven integration files (`base`, `png`, `zlib`, `sixel`, `kitty`, `iterm2`,
  `store`) plus inline unit tests cover decoding, quotas, replies, LRU eviction,
  replacement, `clear` and hostile inputs without panics.
- Next: split large files per RFMT, add fuzz targets/benchmarks, add golden
  fixtures and additional protocol edge cases, and keep the host rendering
  contract documented in `window`/`render`.
