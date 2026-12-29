# Uso de corvnox-graphics

[English](../en/03-usage.md) | Español

`corvnox-graphics` no tiene dependencias; añádelo desde su repositorio:

```toml
[dependencies]
corvnox-graphics = { git = "https://github.com/corvnox/graphics" }
```
## Decodificar una carga directamente

```rust
use corvnox_graphics::{decode_sixel, Limits};
let image = decode_sixel([0, 0, 0], b"\"1;1;2;2#1;2;100;0;0@@", &Limits::default()).expect("sixel");
assert_eq!((image.width, image.height), (2, 2));
assert_eq!(&image.pixels[..4], &[255, 0, 0, 255]);
```

`decode_png`, `decode_base64` e `inflate_zlib` exponen el mismo contrato
acotado; una entrada mala o fuera de límite devuelve `GraphicsError`.
## Enrutar cargas por el almacén

```rust
use corvnox_graphics::{GraphicsPayload, GraphicsStore, Limits};
let mut store = GraphicsStore::new(Limits::default());
store.set_cell_size(8, 16);
let outcome = store.handle(GraphicsPayload::Sixel {
    params: [0, 1, 0], payload: b"\"1;1;1;1#1;2;100;0;0@", row: 2, col: 3,
});
assert!(outcome.changed && store.last_error().is_none());
let placement = store.placements()[0];
assert_eq!((placement.row, placement.col), (2, 3));
assert!(store.image(1).is_some());
```

El almacén asigna ids desde 1, aplica la política de cuotas y registra fallos en
`last_error()` sin entrar en pánico. `handle` devuelve `GraphicsOutcome
{ changed, replies }`.
## Kitty graphics, animación y respuestas

```rust
use corvnox_graphics::{GraphicsPayload, GraphicsStore, Limits};
let mut store = GraphicsStore::new(Limits::default());
store.set_cell_size(8, 16);
let out = store.handle(GraphicsPayload::Kitty {
    payload: b"a=T,f=32,s=1,v=1,i=7,c=2,r=1;/wAA/w==", row: 0, col: 0,
});
assert_eq!(out.replies, vec![b"\x1b_Gi=7;OK\x1b\\".to_vec()]);
// Fotograma 2 verde opaco, gap de 100ms; luego bucle (s=3).
let _ = store.handle(GraphicsPayload::Kitty {
    payload: b"a=f,i=7,f=32,s=1,v=1,z=100;AP8A/w==", row: 0, col: 0,
});
let _ = store.handle(GraphicsPayload::Kitty {
    payload: b"a=a,i=7,s=3", row: 0, col: 0,
});
assert!(store.tick_ms(100));
assert_eq!(store.current_frame_number(7), Some(2));
let _ = store.image_frame(7, 250); // selección pura por tiempo
```

Las respuestas Kitty ya están enmarcadas (`ESC _ G ... ESC \`); escríbelas al PTY
mediante el host. Los modos silenciosos `q=1`/`q=2` suprimen respuestas.
## Colocaciones relativas, marcadores y borrado

```rust
use corvnox_graphics::{GraphicsPayload, GraphicsStore, Limits};
let mut store = GraphicsStore::new(Limits::default());
store.set_cell_size(1, 1);
let _ = store.handle(GraphicsPayload::Kitty {
    payload: b"a=T,f=32,s=1,v=1,i=10,p=5;AAAAAA==", row: 2, col: 3,
});
let _ = store.handle(GraphicsPayload::Kitty {
    payload: b"a=p,i=10,p=6,P=10,Q=5,H=2,V=1", row: 0, col: 0,
});
assert_eq!(store.placement_meta(6).unwrap().parent, Some((10, 5)));
let _ = store.handle(GraphicsPayload::Kitty {
    payload: b"a=d,d=p,p=5", row: 0, col: 0, // cascada al hijo p=6
});
assert!(store.placements().is_empty());
```

`U=1` guarda un indicador de colocación virtual de marcador Unicode en
`placement_meta`; renderizar `U+10EEEE` + diacríticos + id de imagen en color de
primer plano en la rejilla es responsabilidad del renderer/host.
## Errores, cuotas y límites

`Limits::default()` permite 64 MiB de bytes decodificados, 8192 px de dimensión,
256 imágenes, 1024 colocaciones y 16 MiB de carga. `AnimationLimits::default()`
permite 256 fotogramas por imagen, 4096 fotogramas totales, 64 MiB de animación,
600000 ms de duración total, 60000 ms por gap y profundidad relativa 32;
`set_animation_limits` los reduce para hosts más estrictos. Los valores cero
rechazan sin entrar en pánico; `clear()` reinicia imágenes, fotogramas,
colocaciones, metadatos, recuentos y estado de decodificadores.
## Notas de comportamiento

- `no_std` + `alloc`, prohíbe `unsafe`, sin dependencias; sin acceso a SO, archivos, memoria compartida, red o renderer. El host posee renderizado y respuestas al PTY.
- Kitty `t=f`/`t=t`/`t=s` devuelven `EBADF`; solo se decodifican PNG directo, RGB/RGBA crudo con `o=z` opcional y Sixel. iTerm2 no PNG se rechaza.
- `tick_ms`/`advance_animation` son deterministas (sin reloj); `image(id)` devuelve el fotograma actual o el primero; `image_frame(id, time_ms)` no tiene estado.
