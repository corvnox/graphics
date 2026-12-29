# Compilación y pruebas

## Toolchain y edición

- Toolchain `1.100.0` fijado en `rust-toolchain.toml` (`rustfmt`, `clippy`,
  perfil minimal).
- Edición 2024; MSRV `rust-version = "1.100"`; paquete `corvnox-graphics`
  v0.1.0.
- `src/lib.rs` tiene `#![no_std]`, `#![forbid(unsafe_code)]`,
  `#![warn(missing_docs)]` y `extern crate alloc`.
- Sin dependencias en `Cargo.toml` (ni crates.io, ni git, ni crates de ruta).
  `Cargo.lock` se versiona en la raíz del repositorio.
- `deny.toml` permite solo `GPL-3.0-or-later`, ignora crates privados del
  workspace, niega versiones duplicadas y avisos yanked.

## Estructura

- `src/lib.rs` solo cablea módulos y reexporta. Los decodificadores pequeños
  siguen planos (`base64.rs`, `error.rs`, `iterm2.rs`, `png.rs`, `sixel.rs`,
  `types.rs`, `zlib.rs`); `kitty/` y `store/` son carpetas de responsabilidad
  RFMT con `mod.rs` solo de cableado y archivos hermanos <=~250 líneas.
- `tests/` tiene nueve archivos de integración: `base.rs`, `png.rs`, `sixel.rs`,
  `kitty.rs`, `kitty_animation.rs`, `kitty_placements.rs`, `iterm2.rs`,
  `store.rs`, `zlib.rs`.
- `docs/` contiene documentación bilingüe EN/ES más `docs/README.md`.

## Comandos

Desde la raíz del repositorio:

```sh
cargo build
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test
```

## CI

`.github/workflows/ci.yml` corre en pushes a `main` y pull requests con permiso
`contents: read` sobre `ubuntu-latest`. Las acciones de checkout y
`dtolnay/rust-toolchain` están fijadas por SHA; instala Rust 1.100.0 con
`rustfmt` y `clippy`, y ejecuta formato, clippy `-D warnings` y `cargo test`.
`deny.toml` no está conectado al CI.

## Pruebas

Las pruebas de integración importan mediante `corvnox_graphics` y usan fixtures
deterministas en memoria (sin red, sistema de archivos, relojes ni crates
externos). Cubren: `GraphicsError`, valores por defecto de `Limits` y validación
de `RgbaImage`; Base64 válido/inválido/relleno/límites; zlib bloques
almacenado/fijo/dinámico/vacío, cabeceras/Adler-32 erróneos, truncado/bytes
sobrantes, límites de salida, streams hostiles y mutación de bits; PNG tipos de
color, 8/16 bits, filtros, múltiples `IDAT`, CRC, cuotas, cabeceras/paleta/tRNS/
IDAT inválidos, truncado y mutación de bytes; sixel paleta, repeticiones, recorte
por raster, CR/LF, transparencia, límites y entrada malformada; Kitty
transmitir/colocar/borrar/consultar, troceado, modos silenciosos, errores y `G`
inicial; iTerm2 simple/troceado, dimensiones, `inline=0`, límites y rechazo de no
PNG; store colocaciones, cuotas, expulsión LRU, reemplazo, `clear` y cargas
hostiles sin pánicos. Las pruebas unitarias en línea viven en `base64.rs`,
`error.rs` y `types.rs`.

## Cabeceras de licencia

Cada archivo fuente y de prueba empieza con
`// SPDX-License-Identifier: GPL-3.0-or-later`. `LICENSE` es el texto completo de
GNU GPL v3; `NOTICE` declara la concesión GPL-3.0-or-later. La documentación es
CC-BY-SA-4.0 salvo que se indique otra cosa.
