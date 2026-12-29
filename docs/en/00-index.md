# corvnox-graphics — index

English | [Español](../es/00-index.md) · [Docs root](../README.md)

## Purpose

`corvnox-graphics` is the bounded terminal graphics protocol layer for Corvnox
Terminal. It decodes Sixel, Kitty graphics (APC `G`), iTerm2 OSC 1337 and PNG
payloads into RGBA8 images, and stores images, animation frames and placements
under explicit quotas. It is `#![no_std]` + `alloc`, forbids `unsafe`, has zero
external dependencies and no OS, filesystem, network or renderer coupling.

## Current milestone

Single-crate v0.1.0 (edition 2024, MSRV 1.100, package `corvnox-graphics`):

- Local bounded Base64, zlib/DEFLATE (stored, fixed, dynamic Huffman, Adler-32)
  and PNG (CRC-32, color types 0/2/3/4/6, 8/16-bit, filters 0-4).
- Sixel DCS decoder, Kitty graphics decoder and iTerm2 OSC 1337 decoder.
- Kitty animation (`a=f` frames, `a=a` control, `a=c` compose), relative
  placements (`P`/`Q`/`H`/`V`, cycle/depth checks, cascade delete), `C=1`,
  source-rectangle keys and `U=1` Unicode placeholder metadata; file, temp and
  shared-memory media (`t=f`/`t=t`/`t=s`) return `EBADF`.
- `GraphicsStore`: LRU image/byte/count quotas, placement quota, animation
  frame/byte/duration/gap quotas, bounded chunk state, deterministic
  `tick_ms`/`image_frame` selection, delete selectors (all, placements, image,
  placement, cell, cursor, column, row, range, frames), automatic ids and
  non-panicking hostile input handling.
- Nine integration test files under `tests/` plus inline unit tests.
- Not yet: renderer/compositing into a surface, cell-grid Unicode placeholder
  rendering, Kitty file/temp/shm transmission, non-PNG iTerm2 formats and
  further RFMT splits of the remaining large decoders.

## Documentation map

| # | English | Español |
|---|---|---|
| 00 | [Index](00-index.md) | [Índice](../es/00-index.md) |
| 01 | [Specification](01-specification.md) | [Especificación](../es/01-specification.md) |
| 02 | [Build](02-build.md) | [Compilación](../es/02-build.md) |
| 03 | [Usage](03-usage.md) | [Uso](../es/03-usage.md) |
| 04 | [Requirements](04-requirements.md) | [Requisitos](../es/04-requirements.md) |

## Dependencies and boundaries

None: no crates.io or git dependencies and no `corvnox-*` dependency. The
`window`/`render` host (outside this repo) maps `corvnox_kernel::GraphicsEvent`
payloads into `GraphicsStore::handle` and converts placements into renderer
image layers. No lower layer depends on this crate.

## License

- Code: `GPL-3.0-or-later` (`../../LICENSE`, `../../NOTICE`).
- Documentation: `CC-BY-SA-4.0` unless stated otherwise; code snippets inherit
  `GPL-3.0-or-later`.
