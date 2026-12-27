# Uso de corvnox-graphics

[English](../en/03-usage.md) | Español

`corvnox-graphics` no tiene dependencias; añádelo desde su repositorio:

```toml
[dependencies]
corvnox-graphics = { git = "https://github.com/corvnox/graphics" }
```

## Decodificar una carga sixel directamente

```rust
use corvnox_graphics::{decode_sixel, Limits};

let limits = Limits::default();
let payload = b"\"1;1;2;2#1;2;100;0;0@@";
let image = decode_sixel([0, 0, 0], payload, &limits).expect("sixel");
assert_eq!((image.width, image.height), (2, 2));
assert_eq!(&image.pixels[..4], &[255, 0, 0, 255]); // fila 0, columna 0
assert_eq!(&image.pixels[8..12], &[0, 0, 0, 255]); // fila 1, columna 0
```

`decode_png`, `decode_base64` e `inflate_zlib` exponen el mismo contrato acotado;
cada decodificador devuelve `GraphicsError` ante entrada mala o fuera de límite.

## Enrutar cargas por el almacén

```rust
use corvnox_graphics::{GraphicsPayload, GraphicsStore, Limits};

let mut store = GraphicsStore::new(Limits::default());
store.set_cell_size(8, 16);
let outcome = store.handle(GraphicsPayload::Sixel {
    params: [0, 1, 0], // P2 == 1: fondo transparente
    payload: b"\"1;1;1;1#1;2;100;0;0@",
    row: 2,
    col: 3,
});
assert!(outcome.changed);
assert!(store.last_error().is_none());
let placement = store.placements()[0];
assert_eq!((placement.row, placement.col), (2, 3));
assert_eq!((placement.cols, placement.rows), (1, 1));
assert!(store.image(1).is_some());
```

El almacén asigna ids desde 1, aplica la política de cuotas y registra fallos en
`store.last_error()` sin entrar en pánico. `handle` devuelve `GraphicsOutcome
{ changed, replies }`.

## Kitty graphics y respuestas de protocolo

```rust
use corvnox_graphics::{GraphicsPayload, GraphicsStore, Limits};

let mut store = GraphicsStore::new(Limits::default());
store.set_cell_size(8, 16);
let outcome = store.handle(GraphicsPayload::Kitty {
    payload: b"a=T,f=24,s=1,v=1,i=7,c=2,r=1;/wAA",
    row: 0,
    col: 0,
});
assert!(outcome.changed);
assert_eq!(outcome.replies, vec![b"\x1b_Gi=7;OK\x1b\\".to_vec()]);
let placement = store.placements()[0];
assert_eq!((placement.image_id, placement.cols, placement.rows), (7, 2, 1));
```

Las respuestas Kitty ya están enmarcadas (`ESC _ G ... ESC \`); escríbelas de
vuelta al PTY mediante el host, por ejemplo `Pane::send_protocol_reply` en
`corvnox-session`. Los modos silenciosos `q=1` y `q=2` suprimen respuestas.

## Errores, cuotas y límites

```rust
use corvnox_graphics::{GraphicsPayload, GraphicsStore, Limits};
let mut store = GraphicsStore::new(Limits::default());
let outcome = store.handle(GraphicsPayload::Sixel {
    params: [0, 0, 0], payload: b"not sixel", row: 0, col: 0,
});
assert!(!outcome.changed && outcome.replies.is_empty());
assert!(store.last_error().is_some());
```

`Limits::default()` permite 64 MiB de bytes decodificados, 8192 px por dimensión,
256 imágenes, 1024 colocaciones y 16 MiB de carga. Reduce los campos para hosts
más estrictos; los valores cero rechazan cargas sin entrar en pánico. `clear()`
descarta imágenes, colocaciones y estado pendiente de decodificadores,
conservando límites y tamaño de celda.

## Notas de comportamiento

- `no_std` + `alloc`, sin `unsafe` ni acceso a SO, archivos, red o renderer;
  el host posee renderizado y enrutado de respuestas al PTY.
- Kitty `t=f` e iTerm2 no PNG se rechazan; solo PNG, RGB/RGBA crudo (con `o=z`
  opcional) y Sixel se decodifican. Las colocaciones están en celdas más
  desplazamientos en píxeles y las dimensiones se acotan con `Limits`.
