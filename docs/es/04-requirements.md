# corvnox-graphics — requisitos

## Funcionales

- Decodificar cargas Base64, zlib/DEFLATE, PNG, Sixel, Kitty graphics y OSC 1337
  de iTerm2 en valores `RgbaImage` validados sin crates externos, SO, sistema de
  archivos, memoria compartida, red ni acceso al renderer.
- Acciones Kitty `a=t/T/p/d/q/f/a/c`; medio solo `d` (`t=f/t=t/s` rechazan con
  `EBADF`); formatos `24`, `32`, `100`; `o=z`; troceado `m=1..0` incluidos
  marcadores `a=f`; silencio `q=0/1/2`; respuestas enmarcadas `OK`/`E<code>:<msg>`.
- Opciones de colocación Kitty `p`, `c/r`, `x/y/X/Y`, `z`, `w/h`, `C=1`, `U=1`,
  relativas `P/Q/H/V`; selectores de borrado `a/A`, `i/I`, `p/P` (id de
  colocación legado o celda x/y), `c/C` cursor, `q/Q` celda+z, `x/X` columna,
  `y/Y` fila, `r/R` rango de imágenes, `f/F` fotogramas; `d=z` ignorado por
  compatibilidad.
- Animación Kitty: fotogramas `a=f` (RGB/RGBA crudo/PNG, zlib, troceado;
  objetivo `r`, base `c`, rectángulo `x/y/s/v`, `X=1` sobrescribir, fondo `Y`,
  gap `z`, `N` transitorio); control `a=a` (`s` estado, `r`+`z` gap, `c` actual,
  `v` bucles); composición `a=c` (`r/c/x/y/X/Y/w/h/C`).
- iTerm2 `File=`, `FilePart=`, `FileEnd` con PNG y dimensiones
  `auto`/celdas/`Npx`/porcentaje; `inline=0` -> `Ignore`; no PNG rechazado.
- Sixel registros de color, atributos raster, repeticiones, CR/LF y
  transparencia `P2`; validar dimensiones antes de asignar.
- `GraphicsStore`: enrutar cargas, ids pedidos/automáticos, colocaciones,
  resolución relativa con validación de padre/ciclo/profundidad y borrado en
  cascada, cuotas LRU de imagen/bytes/recuento/fotogramas, cuotas de animación
  de fotogramas/bytes/duración/gap, `tick_ms`/`advance_animation` deterministas
  e `image_frame` puro, selectores de borrado, `last_error`, accesores de
  metadatos de colocación, `scroll`, `clear`.
- Aplicar valores por defecto de `Limits` (64 MiB bytes, 8192 px, 256 imágenes,
  1024 colocaciones, 16 MiB carga) y `AnimationLimits` (256 fotogramas/imagen,
  4096 totales, 64 MiB animación, 600000 ms duración, 60000 ms gap, profundidad
  32); rechazar con `GraphicsError` o respuesta de error acotada.

## No funcionales

- `#![no_std]` + `alloc`, `#![forbid(unsafe_code)]`, sin dependencias externas.
- Decodificación y almacén deterministas; sin relojes, aleatoriedad, entorno,
  sistema de archivos, memoria compartida ni red.
- Estructura RFMT: `src/kitty/` y `src/store/` divididos en archivos <=~250
  líneas con `mod.rs` solo de cableado; `png.rs`, `zlib.rs`, `sixel.rs`,
  `iterm2.rs` siguen planos hasta su división.
- Documentación bilingüe EN/ES de como máximo 100 líneas con enlaces válidos.
- GPL-3.0-or-later con cabecera SPDX en fuentes/pruebas; docs CC-BY-SA-4.0.

## Seguridad

- Las cargas hostiles nunca entran en pánico: aritmética verificada, slices
  acotados, cuotas comprobadas antes de asignar (rutas `try_reserve_exact`) y
  presupuestos de trabajo acotados en decodificadores, mezcla alfa x/y,
  composición y `tick_ms` (<=4096 transiciones/imagen/llamada).
- PNG verifica CRC-32 y orden; zlib cabecera/retroreferencias/sobrantes/Adler-32;
  dimensiones enormes, bombas zlib, inundaciones de chunks/fotogramas, cuotas de
  duración/gap/bytes/fotogramas y rectángulos fuera de límites rechazan seguro.
- El estado de troceado y transferencias pendientes Kitty/iTerm2 queda acotado
  por cuotas de carga/imagen; fallos del almacén reescriben respuestas `OK` a
  errores de protocolo (`ENOSPC`, `EINVAL`, `ENOENT`, `ENOPARENT`, `ECYCLE`,
  `ETOODEEP`, `EBADF`) y registran `last_error`.
- Sin acceso a archivos/shm: Kitty `t=f`/`t=t`/`t=s` rechazan con `EBADF`;
  iTerm2 no PNG rechazado; metadatos de nombre no se escriben; cargar archivos
  fuera de banda es decisión de política del host.

## Compatibilidad

- Edición 2024, toolchain fijado 1.100.0, MSRV 1.100.
- Librería `no_std + alloc`; los hosts añaden `std` para E/S y respuestas al PTY.
- API pública pre-1.0 (`0.1.0`); cambios aditivos posibles antes de 1.0.
- Sin dependencia de Corvnox en este crate; la integración del host usa
  `corvnox_kernel::GraphicsEvent` fuera del crate.

## Intencionalmente no implementado todavía

- Sin renderizado, composición, superficie alfa, backend GPU, renderizado de
  marcadores Unicode (`U+10EEEE`) en rejilla ni reloj/pausa de animación.
- Sin transmisión Kitty por archivo/temporal/memoria compartida, sin formatos
  iTerm2 distintos de PNG, sin códecs no PNG/JPEG/WebP/GIF.
- Sin división RFMT de `png.rs`, `zlib.rs`, `sixel.rs`, `iterm2.rs`; sin
  objetivos de fuzzing ni banco de benchmarks versionado todavía.

## Pruebas y próximos pasos

- Nueve archivos de integración (`base`, `png`, `zlib`, `sixel`, `kitty`,
  `kitty_animation`, `kitty_placements`, `iterm2`, `store`) más pruebas unitarias
  en línea cubren decodificadores, fixtures de animación/rechazos de cuota,
  errores/cascada de colocaciones relativas, selectores de borrado, metadatos de
  marcador, rechazo de medios, expulsión LRU, reemplazo, `clear`, `scroll` y
  entradas hostiles sin pánicos.
- Próximos pasos: dividir decodificadores grandes según RFMT, añadir objetivos
  de fuzzing/benchmarks, fixtures dorados y mantener documentado el contrato de
  renderizado del host.
