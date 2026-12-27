# Especificación de corvnox-graphics

## Responsabilidades

Convertir cargas de gráficos de terminal en imágenes RGBA8 validadas y
colocaciones de rejilla bajo cuotas estrictas. Es `#![no_std]` + `alloc`, prohíbe
`unsafe` y no hace renderizado, ventanas, SO, archivos, red ni mutación.

## Diseño de módulos (RFMT)

`src/lib.rs` es solo cableado y reexportaciones explícitas; cada otro archivo es
una responsabilidad cohesiva en la raíz (archivo plano por responsabilidad).

| Ruta | Responsabilidad |
|---|---|
| `src/error.rs` | Tipo de mensaje `GraphicsError` (`Display`, `Error`, `From`) |
| `src/types.rs` | Struct de cuotas `Limits` y `RgbaImage` verificado |
| `src/base64.rs` | Decodificador Base64 estricto y acotado |
| `src/zlib.rs` | Inflador RFC 1950/1951 acotado (almacenado/fijo/dinámico) |
| `src/png.rs` | Decodificador PNG acotado (CRC-32, chunks, filtros, `tRNS`) |
| `src/sixel.rs` | Decodificador DECSIXEL DCS acotado |
| `src/kitty.rs` | Decodificador APC de Kitty graphics y respuestas |
| `src/iterm2.rs` | Decodificador de imagen inline OSC 1337 de iTerm2 |
| `src/store.rs` | `GraphicsStore`: imágenes, colocaciones, cuotas, enrutado |

## API pública

- `Limits { max_image_bytes, max_dimension, max_images, max_placements,
  max_payload_bytes }`; `Default` = 64 MiB, 8192 px, 256 imágenes, 1024
  colocaciones, 16 MiB de carga.
- `RgbaImage { width: u32, height: u32, pixels: Vec<u8> }`;
  `new(width, height, pixels)` exige dimensiones no nulas y longitud exacta
  `width * height * 4` con desbordamiento verificado.
- `GraphicsError::new(message)`, `message()`; `Display`, `Error`, `From<&str>`, `From<String>`.
- `decode_base64(input, max_output)`; `inflate_zlib(input, max_output) -> Result<Vec<u8>, GraphicsError>`.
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

## Reglas de decodificación

- Base64 ignora espacio ASCII, exige longitud múltiplo de cuatro, como máximo dos
  `=` finales, bits sin usar en cero y comprueba `max_output` antes de asignar.
- zlib verifica método, ventana, FCHK y rechaza diccionarios predefinidos; el
  `inflate_zlib` superior rechaza bytes sobrantes y verifica Adler-32.
- PNG: sin entrelazado, 8/16 bits para tipos 0/2/4/6 y 8 bits para tipo 3;
  `IHDR` primero, `IEND` último, orden de `PLTE`/`tRNS` aplicado, chunks críticos
  desconocidos rechazados, `IDAT` consecutivos concatenados, filtros 0-4
  aplicados, 16 bits conserva el MSB, `tRNS` usa muestras completas; límites
  comprobados desde `IHDR` antes de asignar.
- Sixel admite `#Pc`/`#Pc;2;r;g;b` (0..=100 escalado a 0..=255, 1024 registros),
  raster `"Pan;Pad;Ph;Pv`, `!n`, `$`, `-`; `P2 == 1` es transparente, si no los
  píxeles no pintados usan el registro 0; valida y luego pinta con presupuesto.
- Kitty acepta `G` inicial opcional, acciones `t/T/p/d/q`, medio `d`, formatos
  24/32/100, `o=z`, troceado `m=1..0` por id de imagen, modos silenciosos
  `q=0/1/2`, y emite respuestas `ESC_G i=..;OK` / `E<code>:<msg>`. Claves
  desconocidas se ignoran; medio (`t=f`), formato, compresión o acción no
  admitidos devuelven `EBADF`/`EINVAL`/`ENOSPC`.
- iTerm2 maneja `File=`, `FilePart=`, `FileEnd`, `FileEnd=`; solo PNG (extensión
  y firma verificadas); `inline=0` devuelve `Ignore`; dimensiones aceptan `auto`,
  celdas `N`, píxeles `Npx` y porcentajes (tratados como auto); el estado de
  troceado queda acotado por la cuota de carga.

## Reglas del almacén

- `handle` enruta cargas, registra fallos en `last_error` y nunca entra en
  pánico; las acciones Kitty mutan el estado, las imágenes iTerm2 y sixel se
  colocan en `(row, col)`.
- El tamaño de celda por defecto es 8x16; `set_cell_size` fija cero en 1. Los
  tramos de celda omitidos son `ceil(píxeles / celda)`, mínimo 1.
- Las imágenes usan el id no nulo solicitado o el primero libre; reemplazar una
  imagen libera sus bytes antiguos; la expulsión LRU elimina la imagen menos
  usada recientemente y sus colocaciones al superar cuotas de imagen, bytes o
  recuento.
- Las colocaciones reemplazan el mismo id o expulsan la más antigua en la cuota;
  filas/columnas son al menos 1 y las coordenadas del cursor se fijan en
  `i32::MAX`.
- `image(id)` cuenta como uso; `clear` descarta imágenes, colocaciones, bytes,
  tick LRU, estado pendiente de decodificadores y `last_error`, conservando
  límites y tamaño de celda.

## No-objetivos y planificado

Sin renderizado, composición, ventanas ni GPU; sin animación; sin transmisión
local de archivos (`t=f` se rechaza; el host puede cargar fuera de banda con
consentimiento); sin formatos iTerm2 no PNG; sin dependencias externas ni
`corvnox-*`. Planificado: dividir los decodificadores grandes en carpetas RFMT.
