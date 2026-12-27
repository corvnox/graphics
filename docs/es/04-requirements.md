# corvnox-graphics — requisitos

## Funcionales

- Decodificar cargas Base64, zlib/DEFLATE, PNG, Sixel, Kitty graphics y OSC 1337
  de iTerm2 en valores `RgbaImage` validados sin crates externos, SO, sistema de
  archivos, red ni acceso al renderer.
- Aceptar `G` inicial opcional y acciones `a=t/T/p/d/q` para Kitty; medio `d`,
  formatos `24`, `32` y `100`, `o=z`, transferencias troceadas `m=1..0`, modos
  silenciosos `q=0/1/2`, selectores de borrado `d=a/A/i/I/p/P`, y emitir
  respuestas `OK`/error enmarcadas.
- Aceptar `File=`, `FilePart=`, `FileEnd`, `FileEnd=` de iTerm2 con imágenes PNG
  y dimensiones `auto`/celdas/`Npx`/porcentaje; tratar `inline=0` como `Ignore`;
  rechazar formatos distintos de PNG.
- Decodificar registros de color, atributos raster, repeticiones, CR/LF y
  transparencia `P2` de Sixel; validar dimensiones antes de asignar.
- `GraphicsStore`: enrutar `GraphicsPayload`, guardar imágenes con ids
  solicitados o automáticos, añadir/reemplazar/expulsar colocaciones, aplicar
  cuotas LRU de imagen/bytes/recuento, aplicar selectores de borrado, registrar
  fallos en `last_error` y exponer consultas de imágenes y colocaciones.
- Aplicar los valores por defecto de `Limits` (64 MiB de imágenes, 8192 px de
  dimensión, 256 imágenes, 1024 colocaciones, 16 MiB de carga) y rechazar
  entradas fuera de límite con `GraphicsError` o una respuesta de error acotada.

## No funcionales

- `#![no_std]` + `alloc`, `#![forbid(unsafe_code)]`, sin dependencias externas.
- Decodificación y comportamiento del almacén deterministas; sin relojes,
  aleatoriedad, entorno, sistema de archivos ni red.
- Diseño orientado a RFMT: `lib.rs` de solo cableado, una responsabilidad por
  archivo fuente; los decodificadores grandes siguen en archivos únicos por ahora.
- Documentación bilingüe EN/ES de como máximo 100 líneas cada una con enlaces
  relativos válidos.
- GPL-3.0-or-later con cabecera SPDX en cada archivo fuente/prueba; docs
  CC-BY-SA-4.0.

## Seguridad

- Las cargas hostiles no deben provocar pánico: todo análisis usa aritmética
  verificada y slices con límites; la asignación se condiciona a `Limits` antes
  de crecer `Vec` (incluidas rutas `try_reserve_exact`) y presupuestos de trabajo
  acotados en decodificadores.
- PNG verifica CRC-32 en cada chunk, rechaza chunks críticos desconocidos, aplica
  el orden de chunks y valida `PLTE`/`tRNS`; zlib valida cabeceras, comprueba
  límites de retroreferencia, rechaza datos sobrantes y verifica Adler-32.
- El estado de troceado y transferencias pendientes de Kitty/iTerm2 está acotado
  por cuotas de carga e imagen; `GraphicsStore::handle` captura errores en vez
  de entrar en pánico.
- Sin acceso a archivos: Kitty `t=f` se rechaza (`EBADF`) y el iTerm2 no PNG se
  rechaza; la carga de archivos fuera de banda es decisión del host/política.

## Compatibilidad

- Edición 2024, toolchain fijado 1.100.0, MSRV 1.100; características de Rust
  1.100 como `Option::is_none_or`, `as_chunks` y `div_ceil`.
- Librería `no_std + alloc`; las aplicaciones anfitrionas añaden `std` para E/S
  y respuestas al PTY.
- API pública pre-1.0 (`0.1.0`); puede haber cambios incompatibles antes de 1.0.
- Usa `corvnox_kernel::GraphicsEvent` solo en la integración del host fuera de
  este crate; el crate en sí no tiene dependencia de Corvnox.

## Intencionalmente no implementado todavía

- Sin renderizado, composición, mezcla alfa, salida a superficie ni backend GPU.
- Sin planificación ni temporización de fotogramas de animación; los fotogramas
  Kitty se manejan solo como imágenes/colocaciones transmitidas.
- Sin transmisión de archivos Kitty (`t=f`), transmisión por memoria compartida,
  formatos iTerm2 crudos distintos de PNG ni códecs de imagen no PNG.
- Sin división RFMT en carpetas de `kitty.rs`, `png.rs`, `zlib.rs`, `sixel.rs`,
  `iterm2.rs`, `store.rs`; sin benchmarks ni objetivos de fuzzing todavía (las
  pruebas de mutación son en proceso).

## Pruebas y próximos pasos

- Siete archivos de integración (`base`, `png`, `zlib`, `sixel`, `kitty`,
  `iterm2`, `store`) más pruebas unitarias en línea cubren decodificación,
  cuotas, respuestas, expulsión LRU, reemplazo, `clear` y entradas hostiles sin
  pánicos.
- Próximos pasos: dividir archivos grandes según RFMT, añadir objetivos de
  fuzzing/benchmarks, añadir fixtures dorados y casos límite de protocolo, y
  mantener el contrato de renderizado del host documentado en `window`/`render`.
