# Using corvnox-graphics

English | [Español](../es/03-usage.md)

`corvnox-graphics` has no dependencies; add it from its repository:

```toml
[dependencies]
corvnox-graphics = { git = "https://github.com/corvnox/graphics" }
```
## Decode a payload directly

```rust
use corvnox_graphics::{decode_sixel, Limits};
let image = decode_sixel([0, 0, 0], b"\"1;1;2;2#1;2;100;0;0@@", &Limits::default()).expect("sixel");
assert_eq!((image.width, image.height), (2, 2));
assert_eq!(&image.pixels[..4], &[255, 0, 0, 255]);
```

`decode_png`, `decode_base64` and `inflate_zlib` expose the same bounded
contract; malformed or over-limit input returns `GraphicsError`.
## Route payloads through the store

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

The store assigns ids from 1, applies quota policy and records failures in
`last_error()` instead of panicking. `handle` returns `GraphicsOutcome
{ changed, replies }`.
## Kitty graphics, animation and replies

```rust
use corvnox_graphics::{GraphicsPayload, GraphicsStore, Limits};
let mut store = GraphicsStore::new(Limits::default());
store.set_cell_size(8, 16);
let out = store.handle(GraphicsPayload::Kitty {
    payload: b"a=T,f=32,s=1,v=1,i=7,c=2,r=1;/wAA/w==", row: 0, col: 0,
});
assert_eq!(out.replies, vec![b"\x1b_Gi=7;OK\x1b\\".to_vec()]);
// Frame 2 opaque green, 100ms gap; then loop (s=3).
let _ = store.handle(GraphicsPayload::Kitty {
    payload: b"a=f,i=7,f=32,s=1,v=1,z=100;AP8A/w==", row: 0, col: 0,
});
let _ = store.handle(GraphicsPayload::Kitty {
    payload: b"a=a,i=7,s=3", row: 0, col: 0,
});
assert!(store.tick_ms(100));
assert_eq!(store.current_frame_number(7), Some(2));
let _ = store.image_frame(7, 250); // pure time-based selection
```

Kitty replies are framed (`ESC _ G ... ESC \`); write them to the PTY through
the host. Quiet modes `q=1`/`q=2` suppress replies.
## Relative placements, placeholders and deletion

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
    payload: b"a=d,d=p,p=5", row: 0, col: 0, // cascades to child p=6
});
assert!(store.placements().is_empty());
```

`U=1` stores a Unicode placeholder virtual-placement flag in `placement_meta`;
rendering `U+10EEEE` + diacritics + foreground image id in the cell grid is the
renderer/host's responsibility.
## Errors, quotas and limits

`Limits::default()` allows 64 MiB decoded bytes, 8192 px dimension, 256 images,
1024 placements and 16 MiB payload. `AnimationLimits::default()` allows 256
frames per image, 4096 total frames, 64 MiB animation bytes, 600000 ms total
duration, 60000 ms per gap and relative depth 32; `set_animation_limits` lowers
them for stricter hosts. Zero values reject without panicking; `clear()`
resets images, frames, placements, metadata, counts and decoder state.
## Behavioral notes

- `no_std` + `alloc`, forbids `unsafe`, zero deps; no OS, filesystem, shared memory, network or renderer access. Host owns rendering and PTY replies.
- Kitty `t=f`/`t=t`/`t=s` return `EBADF`; only direct PNG, raw RGB/RGBA with optional `o=z` and Sixel are decoded. Non-PNG iTerm2 is rejected.
- `tick_ms`/`advance_animation` are deterministic (no wall clock); `image(id)`
  returns current/first frame; `image_frame(id, time_ms)` is stateless.

