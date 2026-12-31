// SPDX-License-Identifier: GPL-3.0-or-later

//! Kitty animation chunk and rectangle bound tests.

use super::encoding::{encode_base64, stored_zlib};
use super::protocol::{has_reply, kitty, kitty_raw, solid_rgba};
use corvnox_graphics::{GraphicsStore, Limits};

#[test]
pub(super) fn frame_chunk_bounds() {
    let limits = Limits::default();
    let mut store = GraphicsStore::new(limits);
    store.set_cell_size(1, 1);
    let out = kitty(&mut store, "a=t,f=32,s=1,v=1,i=1", &[1, 2, 3, 4], 0, 0);
    assert!(out.changed);
    assert_eq!(store.image_count(), 1);

    let out = kitty_raw(&mut store, b"a=f,i=1,f=24,s=4294967295,v=1;AAAA", 0, 0);
    assert!(has_reply(&out, "EINVAL") || has_reply(&out, "ENOSPC"));
    assert_eq!(store.animation_frame_count(1), Some(1));

    // Zlib bomb (inflates far beyond declared frame size) is rejected.
    let bomb = stored_zlib(&vec![0u8; 4096]);
    let out = kitty(&mut store, "a=f,i=1,f=32,s=1,v=1,o=z", &bomb, 0, 0);
    assert!(has_reply(&out, "EINVAL"));
    assert_eq!(store.animation_frame_count(1), Some(1));
    assert_eq!(store.total_frame_count(), 1);

    // Frame rectangle outside the root image is rejected by the store.
    let mut out = b"a=f,i=1,f=32,s=2,v=2;".to_vec();
    out.extend_from_slice(&encode_base64(&solid_rgba(2, 2, [1, 2, 3, 4])));
    let out = kitty_raw(&mut store, &out, 0, 0);
    assert!(has_reply(&out, "EINVAL"));
    assert_eq!(store.animation_frame_count(1), Some(1));

    // Chunked frame payload over max_payload_bytes is rejected and dropped.
    let small_payload = Limits {
        max_payload_bytes: 8,
        ..Limits::default()
    };
    let mut chunked = GraphicsStore::new(small_payload);
    kitty(&mut chunked, "a=t,f=32,s=1,v=1,i=1", &[0, 0, 0, 255], 0, 0);
    let start = b"a=f,i=1,f=32,s=1,v=1,m=1;AAAA".to_vec();
    let outcome = kitty_raw(&mut chunked, &start, 0, 0);
    assert!(outcome.replies.is_empty());
    let overflow = b"a=f,m=0;AAAAAAAA".to_vec();
    let outcome = kitty_raw(&mut chunked, &overflow, 0, 0);
    assert!(has_reply(&outcome, "ENOSPC"));
    assert_eq!(chunked.animation_frame_count(1), Some(1));
    let orphan = b"a=f,m=0;AAAA".to_vec();
    let outcome = kitty_raw(&mut chunked, &orphan, 0, 0);
    assert!(has_reply(&outcome, "EINVAL"));
}
