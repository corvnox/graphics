# corvnox-graphics — resumen

Librería local y acotada de protocolos de imagen para Corvnox Terminal.
Decodifica cargas de gráficos de terminal en imágenes RGBA8 y colocaciones con
cuotas, sin dependencias de SO, sistema de archivos, red ni renderer.

## Estructura

- `src/base64.rs` — Base64 estricto y acotado.
- `src/zlib.rs` — zlib/DEFLATE local (almacenado, fijo, dinámico, Adler-32).
- `src/png.rs` — decodificador PNG local (CRC32, tipos 0/2/3/4/6, 8/16 bits,
  filtros 0–4, límites antes de asignar).
- `src/sixel.rs` — decodificador Sixel DCS (colores, raster, repeticiones, CR/LF).
- `src/kitty.rs` — parser APC de Kitty graphics (`a=t/T/p/d/q`, RGB/RGBA/PNG,
  `o=z`, troceado, colocaciones, respuestas de consulta).
- `src/iterm2.rs` — imágenes inline OSC 1337 `File`/`FilePart`/`FileEnd`.
- `src/store.rs` — `GraphicsStore`: imágenes, colocaciones y cuotas LRU.

## API pública

- `Limits`, `RgbaImage`, `GraphicsError`, `GraphicsPayload`, `GraphicsOutcome`,
  `GraphicsStore`, `Placement`.
- `decode_base64`, `inflate_zlib`, `decode_png`, `decode_sixel`.
- `KittyDecoder`, `Iterm2Decoder` para cargas en streaming/troceadas.

`GraphicsStore::handle` recibe cargas reenviadas por el kernel
(`CoreEvent::Graphics`), aplica cuotas por defecto (64 MiB de imágenes, 8192 px
de dimensión, 256 imágenes, 1024 colocaciones, 16 MiB de carga) y guarda
errores en `last_error` sin entrar en pánico. `set_cell_size` calcula el tamaño
de colocación en celdas.

## Límites

- Sin renderer, ventana, SO, archivos ni red; sin crates externos.
- Los tipos de archivo (`t=f`) y formatos iTerm2 distintos de PNG se rechazan
  localmente; el host puede añadir carga local con consentimiento.
- Entradas hostiles quedan acotadas; la animación aún no se planifica.

## Compilar y probar

```sh
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test
```

Ver el [README](../../README.md) y los docs de `window` para la integración
(`ImageLayer` y respuestas al PTY).
