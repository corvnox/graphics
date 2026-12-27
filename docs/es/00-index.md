# corvnox-graphics — índice

[English](../en/00-index.md) | Español · [Raíz de docs](../README.md)

## Propósito

`corvnox-graphics` es la capa acotada de protocolos de gráficos de terminal para
Corvnox Terminal. Decodifica cargas Sixel, Kitty graphics (APC `G`), iTerm2
OSC 1337 y PNG en imágenes RGBA8, y almacena imágenes y colocaciones bajo cuotas
explícitas. Es `#![no_std]` + `alloc`, prohíbe `unsafe`, no tiene dependencias
externas ni acoplamiento a SO, sistema de archivos, red o renderer.

## Hito actual

Crate único v0.1.0 (edición 2024, MSRV 1.100, paquete `corvnox-graphics`):

- Base64, zlib/DEFLATE (almacenado, fijo, dinámico Huffman, Adler-32) y PNG
  (CRC-32, tipos de color 0/2/3/4/6, 8/16 bits, filtros 0-4) locales y acotados.
- Decodificadores Sixel DCS, Kitty graphics e iTerm2 OSC 1337.
- `GraphicsStore`: cuotas LRU de imágenes/bytes/recuento, cuota de colocaciones,
  estado de troceado acotado, ids automáticos y manejo de entradas hostiles sin
  pánicos.
- Siete archivos de pruebas de integración bajo `tests/` más pruebas unitarias en
  línea.
- Pendiente: renderizado/composición en superficie, planificación de fotogramas
  de animación, transmisión de archivos Kitty (`t=f`), formatos iTerm2 distintos
  de PNG y división RFMT en carpetas de los archivos de decodificador grandes.

## Mapa de documentación

| # | English | Español |
|---|---|---|
| 00 | [Index](../en/00-index.md) | [Índice](00-index.md) |
| 01 | [Specification](../en/01-specification.md) | [Especificación](01-specification.md) |
| 02 | [Build](../en/02-build.md) | [Compilación](02-build.md) |
| 03 | [Usage](../en/03-usage.md) | [Uso](03-usage.md) |
| 04 | [Requirements](../en/04-requirements.md) | [Requisitos](04-requirements.md) |

## Dependencias y límites

Ninguna: sin dependencias de crates.io ni git y sin dependencia `corvnox-*`. El
host `window`/`render` (fuera de este repo) mapea cargas
`corvnox_kernel::GraphicsEvent` a `GraphicsStore::handle` y convierte
colocaciones en capas de imagen del renderizador. Ninguna capa inferior depende
de este crate.

## Licencia

- Código: `GPL-3.0-or-later` (`../../LICENSE`, `../../NOTICE`).
- Documentación: `CC-BY-SA-4.0` salvo que se indique otra cosa; los fragmentos de
  código heredan `GPL-3.0-or-later`.
