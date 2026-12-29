# Especificación de corvnox-graphics
## Responsabilidades

Convertir cargas de gráficos de terminal en imágenes RGBA8, fotogramas y
colocaciones de rejilla validadas bajo cuotas estrictas. `#![no_std]` + `alloc`,
prohíbe `unsafe`; sin renderizado, ventanas, SO, archivos, memoria compartida,
red ni mutación de estado de terminal.
## Diseño de módulos (RFMT)

`src/lib.rs` y cada `mod.rs` son solo cableado y reexportaciones explícitas.

| Ruta | Responsabilidad |
|---|---|
| `src/error.rs`, `types.rs` | `GraphicsError`, `Limits`, `RgbaImage` |
| `src/base64.rs`, `zlib.rs`, `png.rs` | Decodificadores Base64, inflate y PNG acotados |
| `src/sixel.rs`, `iterm2.rs` | Decodificadores Sixel DCS y iTerm2 OSC 1337 |
| `src/kitty/` | `decoder`, `control`, `keys`, `replies`, `transmit`, `place`, `delete`, `query`, `animation`, `types` |
| `src/store/` | `state`, `types`, `routing`, `kitty_actions`, `images`, `placements`, `geometry`, `delete`, `animation`, `frame_store`, `compose`, `frames`, `replies` |
## API pública

- `Limits { max_image_bytes, max_dimension, max_images, max_placements,
  max_payload_bytes }`: 64 MiB, 8192 px, 256 imágenes, 1024 colocaciones, 16 MiB.
  `AnimationLimits`: 256 fotogramas, 4096 totales, 64 MiB de animación,
  600000 ms duración, 60000 ms gap, profundidad 32. `RgbaImage::new`,
  `GraphicsError`.
- `decode_base64`, `inflate_zlib`, `decode_png`, `decode_sixel`;
  `KittyDecoder::{new, reset, handle(payload, &Limits, cw, ch) -> KittyOutcome}`;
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
## Reglas de decodificación

- Base64 ignora espacio ASCII, exige longitud % 4 == 0, como máximo dos `=`, bits sin usar en cero y comprueba `max_output` antes de asignar. zlib verifica método, ventana, FCHK, rechaza diccionarios y bytes sobrantes.
- PNG: sin entrelazado, 8/16 bits tipos 0/2/4/6 y 8 bits tipo 3, IHDR primero, IEND último, orden PLTE/tRNS, CRC-32, filtros 0-4, límites desde IHDR. Sixel: `#Pc`, registros RGB, atributos raster, `!n` acotado, `$`, `-`, transparencia `P2`; valida bajo presupuesto antes de pintar.
- Kitty acepta `G` inicial opcional; acciones `t/T/p/d/q/f/a/c`; medio solo `d` (`f`/`t`/`s` -> `EBADF` antes de datos; sin E/S); formatos 24/32/100; `o=z`; troceado `m=1..0` por id de imagen incluidos marcadores `a=f` en continuación; silencio `q=0/1/2`; respuestas `ESC_G i=..;OK` / `E<code>:<msg>`; claves desconocidas ignoradas; datos malformados acotados.
- Claves de colocación Kitty: `i/p/c/r/x/y/X/Y/z/C/U/P/Q/H/V/w/h/N`; `U=1` no puede ser relativa (`EINVAL`). Selectores de borrado: `a/A` colocaciones/todo, `i/I` imagen o imagen+colocación (id global de colocación), `p/P` id de colocación legado si hay `p`, si no celda x/y 1-based, `c/C` cursor, `q/Q` celda+z, `x/X` columna (1-based), `y/Y` fila (1-based), `r/R` rango de imágenes, `f/F` fotogramas; `d=z` sigue `Ignore` por compatibilidad; selectores no admitidos son `Ignore`.
- Animación Kitty: `a=f` fotograma (`r` objetivo de edición, `c` fotograma base, rectángulo `x/y/s/v`, `X=1` sobrescribir, fondo `Y` 0xRRGGBBAA, `z` gap, `N` transitorio); `a=a` control (`s` 1 parar/2 carga/3 ejecutar, `r`+`z` gap, `c` fotograma actual, `v` bucles: 1 infinito, v>1 repite v-1 veces); `a=c` composición (`r` origen, `c` destino, `x/y/X/Y/w/h/C`). iTerm2: solo PNG, `File`/`FilePart`/`FileEnd`, `inline=0` -> `Ignore`.
## Reglas del almacén

- El enrutado registra fallos en `last_error` y nunca entra en pánico. Celda por defecto 8x16; cero se fija en 1; tramos omitidos `ceil(píxeles / celda)`, mínimo 1.
- Las imágenes usan id no nulo pedido o el primero libre; reemplazar libera bytes/fotogramas antiguos conservando colocaciones; LRU (menos reciente, menor id) expulsa imágenes y colocaciones al superar cuotas de imagen/bytes/fotogramas.
- Fotogramas: el 1 es la raíz; los nuevos reciben números secuenciales, gap por defecto 40ms (cero ignorado), gap negativo es sin pausa; cuotas de fotogramas por imagen, totales, bytes de animación no raíz, gap y duración rechazan con `ENOSPC`. Límites de rectángulo/composición rechazan `EINVAL`; imágenes o fotogramas ausentes `ENOENT`; composición solapada en el mismo fotograma `EINVAL`.
- Animación determinista sin reloj: `tick_ms(elapsed_ms)` avanza animaciones con transiciones acotadas por imagen y devuelve true si cambió el fotograma; `image(id)` devuelve actual/primero y cuenta como uso; `current_frame(id)` es solo lectura; `image_frame(id, time_ms)` selecciona por ciclo de gaps desde el fotograma 1. Carga se detiene al final; normal repite; parar reinicia.
- Las colocaciones reemplazan el mismo id o expulsan la más antigua en cuota. Las relativas validan padre (`ENOPARENT`), ciclos (`ECYCLE`) y profundidad (`ETOODEEP`), derivan fila/col como padre + V/H, se desplazan con `scroll` y se borran en cascada con su padre/imagen. Los selectores intersectan celdas, columnas, filas; rango borra imágenes; borrar fotogramas conserva raíz y colocaciones.
- `placement_meta(id)` expone marcador/cursor/fuente/relativa; renderizar `U+10EEEE` en la rejilla es del renderer/host. Accesores de solo lectura exponen estado/tiempo/fotogramas/bytes. `clear` descarta imágenes, fotogramas, colocaciones, metadatos, recuentos, tick LRU y estado pendiente conservando límites, límites de animación y celda.
## No-objetivos y planificado

Sin renderizado, composición, ventanas ni GPU; sin marcadores en rejilla ni reloj de animación; sin transferencia por archivo/memoria compartida (`t=f/t=t/t=s` devuelven `EBADF`; el host puede cargar fuera de banda con consentimiento); sin formatos iTerm2 no PNG; sin dependencias externas ni `corvnox-*`. Planificado: división RFMT de `png`, `zlib`, `sixel`, `iterm2`, objetivos de fuzzing y benchmarks.
