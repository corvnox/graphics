# Using corvnox-graphics

English | [Español](../es/03-usage.md)

`corvnox-graphics` has no dependencies; add it from its repository:

```toml
[dependencies]
corvnox-graphics = { git = "https://github.com/corvnox/graphics" }
```

## Decode a sixel payload directly

```rust
use corvnox_graphics::{decode_sixel, Limits};

let limits = Limits::default();
let payload = b"\"1;1;2;2#1;2;100;0;0@@";
let image = decode_sixel([0, 0, 0], payload, &limits).expect("sixel");
assert_eq!((image.width, image.height), (2, 2));
assert_eq!(&image.pixels[..4], &[255, 0, 0, 255]); // row 0, column 0
assert_eq!(&image.pixels[8..12], &[0, 0, 0, 255]); // row 1, column 0
```

`decode_png`, `decode_base64` and `inflate_zlib` expose the same bounded
contract; every decoder returns `GraphicsError` on malformed or over-limit input.

## Route payloads through the store

```rust
use corvnox_graphics::{GraphicsPayload, GraphicsStore, Limits};

let mut store = GraphicsStore::new(Limits::default());
store.set_cell_size(8, 16);
let outcome = store.handle(GraphicsPayload::Sixel {
    params: [0, 1, 0], // P2 == 1: transparent background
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

The store assigns ids from 1, applies the quota policy and records failures in
`store.last_error()` instead of panicking. `handle` returns `GraphicsOutcome
{ changed, replies }`.

## Kitty graphics and protocol replies

```rust
use corvnox_graphics::{GraphicsPayload, GraphicsStore, Limits};

let mut store = GraphicsStore::new(Limits::default());
store.set_cell_size(8, 16);
// RGB pixel 255,0,0 in base64 is "/wAA".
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

Kitty replies are already framed (`ESC _ G ... ESC \`); write them back to the
PTY through the host, for example `Pane::send_protocol_reply` in
`corvnox-session`. Quiet modes `q=1` and `q=2` suppress replies.

## Errors, quotas and limits

```rust
use corvnox_graphics::{GraphicsPayload, GraphicsStore, Limits};
let mut store = GraphicsStore::new(Limits::default());
let outcome = store.handle(GraphicsPayload::Sixel {
    params: [0, 0, 0], payload: b"not sixel", row: 0, col: 0,
});
assert!(!outcome.changed && outcome.replies.is_empty());
assert!(store.last_error().is_some());
```

`Limits::default()` allows 64 MiB decoded bytes, 8192 px per dimension, 256
images, 1024 placements and a 16 MiB payload. Lower fields for stricter hosts;
zero values reject payloads without panicking. `clear()` drops images,
placements and pending decoder state while keeping limits and cell size.

## Behavioral notes

- The crate is `no_std` + `alloc`, forbids `unsafe` and has no OS, filesystem,
  network or renderer access. The host owns rendering and PTY reply routing.
- Kitty `t=f` (file transmission) and non-PNG iTerm2 images are rejected; only
  PNG, raw RGB/RGBA (with optional `o=z`) and Sixel are decoded.
- Placements are in terminal cells plus pixel offsets; image dimensions are
  clamped by `Limits` before allocation.
