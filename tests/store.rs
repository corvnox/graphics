// SPDX-License-Identifier: GPL-3.0-or-later

//! Public API tests for the graphics image and placement store.

use corvnox_graphics::{
    GraphicsPayload, GraphicsStore, Limits, Placement, RgbaImage, decode_sixel,
};

const ESC_G: &[u8] = b"\x1b_G";
const ST: &[u8] = b"\x1b\\";
const SIGNATURE: [u8; 8] = [0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A];

fn encode_base64(data: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut output = String::new();
    for chunk in data.chunks(3) {
        let first = chunk[0];
        let second = chunk.get(1).copied().unwrap_or(0);
        let third = chunk.get(2).copied().unwrap_or(0);
        output.push(TABLE[usize::from(first >> 2)] as char);
        output.push(TABLE[usize::from(((first & 0x03) << 4) | (second >> 4))] as char);
        if chunk.len() > 1 {
            output.push(TABLE[usize::from(((second & 0x0F) << 2) | (third >> 6))] as char);
        } else {
            output.push('=');
        }
        if chunk.len() > 2 {
            output.push(TABLE[usize::from(third & 0x3F)] as char);
        } else {
            output.push('=');
        }
    }
    output
}

fn adler32(bytes: &[u8]) -> u32 {
    let mut low = 1u32;
    let mut high = 0u32;
    for &byte in bytes {
        low = (low + u32::from(byte)) % 65_521;
        high = (high + low) % 65_521;
    }
    (high << 16) | low
}

fn stored_zlib(data: &[u8]) -> Vec<u8> {
    let mut out = vec![0x78, 0x01, 0x01];
    let length = u16::try_from(data.len()).expect("stored block length");
    out.extend_from_slice(&length.to_le_bytes());
    out.extend_from_slice(&(!length).to_le_bytes());
    out.extend_from_slice(data);
    out.extend_from_slice(&adler32(data).to_be_bytes());
    out
}

fn crc32(bytes: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFFu32;
    for &byte in bytes {
        crc ^= u32::from(byte);
        for _ in 0..8 {
            if crc & 1 != 0 {
                crc = 0xEDB8_8320 ^ (crc >> 1);
            } else {
                crc >>= 1;
            }
        }
    }
    crc ^ 0xFFFF_FFFF
}

fn chunk(kind: &[u8; 4], data: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(12 + data.len());
    out.extend_from_slice(
        &u32::try_from(data.len())
            .expect("chunk length")
            .to_be_bytes(),
    );
    out.extend_from_slice(kind);
    out.extend_from_slice(data);
    let checksum = crc32(&out[4..]);
    out.extend_from_slice(&checksum.to_be_bytes());
    out
}

/// Builds a 2x2 RGBA PNG: row 0 red/green, row 1 blue/white.
fn sample_png() -> Vec<u8> {
    let raw = [
        0, 255, 0, 0, 255, 0, 255, 0, 255, // filter + red, green
        0, 0, 0, 255, 255, 255, 255, 255, 255, // filter + blue, white
    ];
    let mut ihdr = Vec::with_capacity(13);
    ihdr.extend_from_slice(&2u32.to_be_bytes());
    ihdr.extend_from_slice(&2u32.to_be_bytes());
    ihdr.extend_from_slice(&[8, 6, 0, 0, 0]);

    let mut png = SIGNATURE.to_vec();
    png.extend_from_slice(&chunk(b"IHDR", &ihdr));
    png.extend_from_slice(&chunk(b"IDAT", &stored_zlib(&raw)));
    png.extend_from_slice(&chunk(b"IEND", &[]));
    png
}

fn kitty_rgb(control: &str, data: &[u8]) -> Vec<u8> {
    let mut payload = control.as_bytes().to_vec();
    payload.push(b';');
    payload.extend_from_slice(encode_base64(data).as_bytes());
    payload
}

fn kitty(
    store: &mut GraphicsStore,
    payload: &[u8],
    row: u32,
    col: u32,
) -> corvnox_graphics::GraphicsOutcome {
    store.handle(GraphicsPayload::Kitty { payload, row, col })
}

fn sixel(
    store: &mut GraphicsStore,
    payload: &[u8],
    row: u32,
    col: u32,
) -> corvnox_graphics::GraphicsOutcome {
    store.handle(GraphicsPayload::Sixel {
        params: [0, 0, 0],
        payload,
        row,
        col,
    })
}

fn iterm2(
    store: &mut GraphicsStore,
    payload: &[u8],
    row: u32,
    col: u32,
) -> corvnox_graphics::GraphicsOutcome {
    store.handle(GraphicsPayload::Iterm2 { payload, row, col })
}

fn expect_ok_reply(id: u32) -> Vec<u8> {
    let mut reply = ESC_G.to_vec();
    reply.extend_from_slice(format!("i={id};OK").as_bytes());
    reply.extend_from_slice(ST);
    reply
}

const RED_SIXEL: &[u8] = b"\"1;1;2;2#1;2;100;0;0@@";
const PIXEL_SIXEL: &[u8] = b"\"1;1;1;1#1;2;100;0;0@";

#[test]
fn sixel_places_image_at_cursor_with_ceil_cells() {
    let mut store = GraphicsStore::new(Limits::default());
    assert_eq!(store.limits(), Limits::default());
    store.set_cell_size(4, 6);
    store.set_cell_size(0, 0); // Clamped to 1x1.

    let outcome = sixel(&mut store, RED_SIXEL, 2, 3);
    assert!(outcome.changed);
    assert!(outcome.replies.is_empty());
    assert!(store.last_error().is_none());
    assert_eq!(store.image_count(), 1);
    assert_eq!(store.placement_count(), 1);
    assert_eq!(store.total_image_bytes(), 2 * 2 * 4);

    let image = store.image(1).expect("stored sixel image");
    assert_eq!((image.width, image.height), (2, 2));
    assert_eq!(
        store.placements(),
        &[Placement {
            id: 1,
            image_id: 1,
            row: 2,
            col: 3,
            rows: 2,
            cols: 2,
            x_offset: 0,
            y_offset: 0,
            z: 0,
        }]
    );

    store.set_cell_size(3, 1);
    let outcome = sixel(&mut store, RED_SIXEL, 0, 0);
    assert!(outcome.changed);
    let placement = store.placements().last().expect("second placement");
    assert_eq!((placement.id, placement.image_id), (2, 2));
    assert_eq!((placement.cols, placement.rows), (1, 2));

    let outcome = sixel(&mut store, b"not sixel", 0, 0);
    assert!(!outcome.changed);
    assert!(outcome.replies.is_empty());
    assert!(store.last_error().is_some());
    assert_eq!(store.image_count(), 2);
    assert_eq!(store.placement_count(), 2);
}

#[test]
fn iterm2_displays_png_and_places_it_at_cursor() {
    let mut store = GraphicsStore::new(Limits::default());
    let b64 = encode_base64(&sample_png());
    let payload = format!("File=width=10;height=5:{b64}");
    let outcome = iterm2(&mut store, payload.as_bytes(), 4, 5);
    assert!(outcome.changed);
    assert!(outcome.replies.is_empty());
    assert!(store.last_error().is_none());
    assert_eq!(store.image_count(), 1);
    assert_eq!(store.placement_count(), 1);
    assert_eq!(store.total_image_bytes(), 2 * 2 * 4);
    assert_eq!(
        store.placements(),
        &[Placement {
            id: 1,
            image_id: 1,
            row: 4,
            col: 5,
            rows: 5,
            cols: 10,
            x_offset: 0,
            y_offset: 0,
            z: 0,
        }]
    );

    // Without explicit dimensions, cols/rows are ceil(image / cell).
    store.set_cell_size(1, 2);
    let outcome = iterm2(&mut store, format!("File=:{b64}").as_bytes(), 1, 1);
    assert!(outcome.changed);
    let placement = store.placements().last().expect("second placement");
    assert_eq!((placement.id, placement.image_id), (2, 2));
    assert_eq!((placement.cols, placement.rows), (2, 1));

    // Download-only and malformed payloads do not change the scene.
    let outcome = iterm2(&mut store, format!("File=inline=0:{b64}").as_bytes(), 0, 0);
    assert!(!outcome.changed);
    assert_eq!(store.image_count(), 2);
    let outcome = iterm2(&mut store, b"File=:!!!!", 0, 0);
    assert!(!outcome.changed);
    assert!(store.last_error().is_some());
    assert_eq!(store.image_count(), 2);
    assert_eq!(store.placement_count(), 2);

    // Chunked transfer: partial parts do not change, FileEnd displays.
    let split = b64.len() / 2;
    let part = format!("FilePart=:{}", &b64[..split]);
    let outcome = iterm2(&mut store, part.as_bytes(), 0, 0);
    assert!(!outcome.changed);
    let end = format!("FileEnd=:{}", &b64[split..]);
    let outcome = iterm2(&mut store, end.as_bytes(), 0, 0);
    assert!(outcome.changed);
    assert_eq!(store.image_count(), 3);
    assert_eq!(store.placement_count(), 3);
}

#[test]
fn kitty_transmit_place_delete_and_replies() {
    let mut store = GraphicsStore::new(Limits::default());
    store.set_cell_size(1, 1);

    let rgb = [1u8, 2, 3, 4, 5, 6];
    let payload = kitty_rgb("a=T,f=24,s=2,v=1,i=10,p=5,c=3,r=2,X=4,Y=5,z=-1", &rgb);
    let outcome = kitty(&mut store, &payload, 1, 2);
    assert!(outcome.changed);
    assert_eq!(outcome.replies, vec![expect_ok_reply(10)]);
    assert!(store.last_error().is_none());
    assert_eq!(store.image_count(), 1);
    assert_eq!(store.placement_count(), 1);
    assert_eq!(store.total_image_bytes(), 2 * 4);
    assert_eq!(
        store.placements(),
        &[Placement {
            id: 5,
            image_id: 10,
            row: 1,
            col: 2,
            rows: 2,
            cols: 3,
            x_offset: 4,
            y_offset: 5,
            z: -1,
        }]
    );
    assert_eq!(
        store.image(10).expect("kitty image").pixels,
        vec![1, 2, 3, 255, 4, 5, 6, 255]
    );

    // Query produces a reply and marks the outcome changed without mutating.
    let outcome = kitty(&mut store, b"a=q,i=77", 0, 0);
    assert!(outcome.changed);
    assert_eq!(outcome.replies, vec![expect_ok_reply(77)]);
    assert_eq!(store.image_count(), 1);
    assert_eq!(store.placement_count(), 1);

    // Place an existing image at the cursor.
    let outcome = kitty(&mut store, b"a=p,i=10,p=6,c=1,r=1,X=2,Y=3,z=7", 7, 8);
    assert!(outcome.changed);
    assert_eq!(outcome.replies, vec![expect_ok_reply(10)]);
    assert_eq!(store.placement_count(), 2);
    assert_eq!(
        store.placements()[1],
        Placement {
            id: 6,
            image_id: 10,
            row: 7,
            col: 8,
            rows: 1,
            cols: 1,
            x_offset: 2,
            y_offset: 3,
            z: 7,
        }
    );

    // Missing c/r on a=p derive from the stored image and cell size.
    let outcome = kitty(&mut store, b"a=p,i=10,p=8", 3, 4);
    assert!(outcome.changed);
    let derived = store.placements().last().expect("derived placement");
    assert_eq!((derived.cols, derived.rows), (2, 1));

    // Delete one placement.
    let outcome = kitty(&mut store, b"a=d,d=p,p=6", 0, 0);
    assert!(outcome.changed);
    assert!(outcome.replies.is_empty());
    assert_eq!(store.placement_count(), 2);
    assert!(store.placements().iter().all(|placement| placement.id != 6));

    // Delete placements only keeps images.
    let outcome = kitty(&mut store, b"a=d,d=a", 0, 0);
    assert!(outcome.changed);
    assert_eq!(store.image_count(), 1);
    assert_eq!(store.placement_count(), 0);

    // A repeated no-op delete reports no change.
    let outcome = kitty(&mut store, b"a=d,d=a", 0, 0);
    assert!(!outcome.changed);

    // Delete an image and all of its placements.
    kitty(&mut store, b"a=p,i=10,p=9", 0, 0);
    assert_eq!(store.placement_count(), 1);
    let outcome = kitty(&mut store, b"a=d,d=i,i=10", 0, 0);
    assert!(outcome.changed);
    assert_eq!(store.image_count(), 0);
    assert_eq!(store.placement_count(), 0);
    assert_eq!(store.total_image_bytes(), 0);
    assert!(store.image(10).is_none());

    // Auto identifiers for both image and placement start from 1.
    let payload = kitty_rgb("a=T,f=24,s=1,v=1", &[9, 8, 7]);
    let outcome = kitty(&mut store, &payload, 0, 0);
    assert!(outcome.changed);
    assert!(outcome.replies.is_empty());
    assert!(store.image(1).is_some());
    assert_eq!(
        (store.placements()[0].id, store.placements()[0].image_id),
        (1, 1)
    );

    // Delete-all removes images and placements.
    let outcome = kitty(&mut store, b"a=d,d=A", 0, 0);
    assert!(outcome.changed);
    assert_eq!(store.image_count(), 0);
    assert_eq!(store.placement_count(), 0);

    // Invalid image data yields a protocol error reply and captures the error.
    let payload = kitty_rgb("a=T,f=24,s=1,v=1,i=99", &[1, 2, 3]);
    let mut broken = payload;
    let len = broken.len();
    broken[len - 4..].fill(b'!');
    let outcome = kitty(&mut store, &broken, 0, 0);
    assert!(outcome.changed);
    assert_eq!(outcome.replies.len(), 1);
    assert!(store.last_error().is_some());
    assert!(store.image(99).is_none());

    // Placing a missing image is rejected with an error reply.
    let outcome = kitty(&mut store, b"a=p,i=999,p=1", 0, 0);
    assert_eq!(outcome.replies.len(), 1);
    assert!(store.last_error().is_some());
    assert_eq!(store.placement_count(), 0);
}

#[test]
fn placement_quota_evicts_oldest_and_replaces_same_id() {
    let limits = Limits {
        max_placements: 2,
        ..Limits::default()
    };
    let mut store = GraphicsStore::new(limits);
    for (row, col) in [(0, 0), (1, 1), (2, 2)] {
        let outcome = sixel(&mut store, PIXEL_SIXEL, row, col);
        assert!(outcome.changed);
    }
    assert_eq!(store.image_count(), 3);
    assert_eq!(store.placement_count(), 2);
    let ids: Vec<u32> = store
        .placements()
        .iter()
        .map(|placement| placement.id)
        .collect();
    assert_eq!(ids, vec![2, 3]);

    // Replacing a placement by id keeps the count and updates its fields.
    let mut unlimited = GraphicsStore::new(Limits::default());
    let rgb = [1u8, 2, 3, 4, 5, 6];
    let first = kitty_rgb("a=T,f=24,s=2,v=1,i=1,p=7,c=1,r=1", &rgb);
    kitty(&mut unlimited, &first, 0, 0);
    let second = kitty_rgb("a=T,f=24,s=2,v=1,i=2,p=7,c=2,r=3", &rgb);
    let outcome = kitty(&mut unlimited, &second, 4, 5);
    assert!(outcome.changed);
    assert_eq!(unlimited.image_count(), 2);
    assert_eq!(unlimited.placement_count(), 1);
    assert_eq!(
        unlimited.placements(),
        &[Placement {
            id: 7,
            image_id: 2,
            row: 4,
            col: 5,
            rows: 3,
            cols: 2,
            x_offset: 0,
            y_offset: 0,
            z: 0,
        }]
    );

    // Same placement id replaced by a place action referencing another image.
    let outcome = kitty(&mut unlimited, b"a=p,i=1,p=7,c=4,r=2", 9, 8);
    assert!(outcome.changed);
    assert_eq!(unlimited.placement_count(), 1);
    let placement = unlimited.placements()[0];
    assert_eq!((placement.id, placement.image_id), (7, 1));
    assert_eq!((placement.row, placement.col), (9, 8));
    assert_eq!((placement.cols, placement.rows), (4, 2));
}

#[test]
fn image_lru_eviction_removes_placements() {
    let limits = Limits {
        max_images: 2,
        ..Limits::default()
    };
    let mut store = GraphicsStore::new(limits);
    sixel(&mut store, PIXEL_SIXEL, 0, 0);
    sixel(&mut store, PIXEL_SIXEL, 1, 1);
    assert_eq!(store.image_count(), 2);
    assert_eq!(store.placement_count(), 2);

    // Reading image 1 makes image 2 the least-recently-used entry.
    assert!(store.image(1).is_some());
    let outcome = sixel(&mut store, PIXEL_SIXEL, 2, 2);
    assert!(outcome.changed);
    assert_eq!(store.image_count(), 2);
    assert!(store.image(1).is_some());
    assert!(store.image(2).is_none());
    assert!(store.image(3).is_some());
    assert_eq!(store.placement_count(), 2);
    assert!(
        store
            .placements()
            .iter()
            .all(|placement| placement.image_id != 2)
    );
    assert_eq!(store.total_image_bytes(), 2 * 4);

    // A kitty place action also counts as a use of the image.
    let mut store = GraphicsStore::new(Limits {
        max_images: 2,
        ..Limits::default()
    });
    let rgb = [1u8, 2, 3];
    kitty(&mut store, &kitty_rgb("a=t,f=24,s=1,v=1,i=10", &rgb), 0, 0);
    kitty(&mut store, &kitty_rgb("a=t,f=24,s=1,v=1,i=20", &rgb), 0, 0);
    let outcome = kitty(&mut store, b"a=p,i=10,p=1", 0, 0);
    assert!(outcome.changed);
    sixel(&mut store, PIXEL_SIXEL, 0, 0);
    assert!(store.image(10).is_some());
    assert!(store.image(20).is_none());
    assert_eq!(store.image_count(), 2);
}

#[test]
fn bytes_quota_evicts_lru_and_replacement_adjusts_bytes() {
    let limits = Limits {
        max_image_bytes: 8,
        ..Limits::default()
    };
    let mut store = GraphicsStore::new(limits);
    sixel(&mut store, PIXEL_SIXEL, 0, 0);
    sixel(&mut store, PIXEL_SIXEL, 1, 1);
    assert_eq!(store.total_image_bytes(), 8);
    assert!(store.image(1).is_some());
    sixel(&mut store, PIXEL_SIXEL, 2, 2);
    assert_eq!(store.total_image_bytes(), 8);
    assert!(store.image(1).is_some());
    assert!(store.image(2).is_none());
    assert!(store.image(3).is_some());
    assert_eq!(store.image_count(), 2);
    assert_eq!(store.placement_count(), 2);

    // Replacing the same image id replaces its bytes instead of adding them.
    let mut store = GraphicsStore::new(Limits {
        max_image_bytes: 64,
        ..Limits::default()
    });
    let one_pixel = [1u8, 2, 3, 4];
    let two_pixels = [1u8, 2, 3, 4, 5, 6, 7, 8];
    kitty(
        &mut store,
        &kitty_rgb("a=t,f=32,s=1,v=1,i=5", &one_pixel),
        0,
        0,
    );
    kitty(
        &mut store,
        &kitty_rgb("a=t,f=32,s=1,v=1,i=6", &one_pixel),
        0,
        0,
    );
    assert_eq!(store.total_image_bytes(), 8);
    kitty(
        &mut store,
        &kitty_rgb("a=t,f=32,s=2,v=1,i=5", &two_pixels),
        0,
        0,
    );
    assert_eq!(store.image_count(), 2);
    assert_eq!(store.total_image_bytes(), 12);
    assert_eq!(
        store.image(5).expect("replacement image").pixels,
        two_pixels
    );

    // An image larger than the byte limit is rejected.
    let mut tiny = GraphicsStore::new(Limits {
        max_image_bytes: 3,
        ..Limits::default()
    });
    let outcome = sixel(&mut tiny, PIXEL_SIXEL, 0, 0);
    assert!(!outcome.changed);
    assert!(tiny.last_error().is_some());
    assert_eq!(tiny.image_count(), 0);
    assert_eq!(tiny.total_image_bytes(), 0);
}

#[test]
fn clear_resets_images_placements_and_pending_state() {
    let mut store = GraphicsStore::new(Limits::default());
    sixel(&mut store, RED_SIXEL, 1, 1);
    let metadata = kitty_rgb("a=T,f=24,s=1,v=1,i=3,p=4", &[1, 2, 3]);
    kitty(&mut store, &metadata, 2, 2);
    let b64 = encode_base64(&sample_png());
    let part = format!("FilePart=:{}", &b64[..b64.len() / 2]);
    iterm2(&mut store, part.as_bytes(), 0, 0);
    sixel(&mut store, b"bad ", 0, 0);
    assert!(store.last_error().is_some());

    store.clear();
    assert_eq!(store.image_count(), 0);
    assert_eq!(store.placement_count(), 0);
    assert_eq!(store.total_image_bytes(), 0);
    assert!(store.placements().is_empty());
    assert!(store.image(1).is_none());
    assert!(store.last_error().is_none());

    // Pending chunked iTerm2 state is gone after clear.
    let outcome = iterm2(&mut store, b"FileEnd", 0, 0);
    assert!(!outcome.changed);
    assert!(store.last_error().is_some());

    // Automatic identifiers restart from 1 after clear.
    sixel(&mut store, PIXEL_SIXEL, 0, 0);
    assert!(store.image(1).is_some());
    assert_eq!(
        (store.placements()[0].id, store.placements()[0].image_id),
        (1, 1)
    );
}

#[test]
fn hostile_payloads_never_panic_and_capture_errors() {
    let mut store = GraphicsStore::new(Limits::default());
    store.set_cell_size(0, 0);
    // Huge cursor coordinates clamp into the placement coordinate space.
    let outcome = sixel(&mut store, PIXEL_SIXEL, u32::MAX, u32::MAX);
    assert!(outcome.changed);
    let placement = store.placements()[0];
    assert_eq!((placement.row, placement.col), (i32::MAX, i32::MAX));

    let mut store = GraphicsStore::new(Limits::default());
    let kitty_cases: &[&[u8]] = &[
        b"",
        b"G",
        b"a=T",
        b"a=T;!!!!",
        b"a=T,f=24,s=1,v=1,i=1;!!!!",
        b"a=T,f=24,s=1,v=1,i=4294967296;AAAA",
        b"a=T,f=24,s=4294967295,v=4294967295,i=2;AAAA",
        b"a=T,f=24,s=1,v=1,i=3,m=1;AAAA",
        b"m=0;AAAA",
        b"a=p,i=404,p=1",
        b"a=d,d=A",
        b"a=q,i=1,q=2",
        b"\xff\xfe\x00\x1b_G",
        b"a=T,bad",
    ];
    for payload in kitty_cases {
        let outcome = kitty(&mut store, payload, u32::MAX, u32::MAX);
        let _ = outcome.changed;
        let _ = outcome.replies;
    }

    let iterm2_cases: &[&[u8]] = &[
        b"",
        b"File=",
        b"File",
        b"File=:!!!!",
        b"File=size=999999999999999999999999:AAAA",
        b"File=width=999999999999999999999999:AAAA",
        b"File=width=20px;height=20px:AAAA",
        b"FilePart=:AAAA",
        b"FilePart=missing-equals:AAAA",
        b"FileEnd",
        b"FileEnd=",
        b"\xff\xfe\x00",
    ];
    for payload in iterm2_cases {
        let outcome = iterm2(&mut store, payload, 0, 0);
        let _ = outcome.changed;
        let _ = outcome.replies;
    }

    let sixel_cases: &[&[u8]] = &[
        b"",
        b"#",
        b"#1;2;100;0;0;1",
        b"!4294967295~",
        b"!99999999999999999999~",
        b"\"1;1;4294967295;4294967295",
        b"$-$-",
        b"\x00\x7f\x80\xff",
    ];
    for payload in sixel_cases {
        let outcome = sixel(&mut store, payload, 0, 0);
        assert!(!outcome.changed);
        assert!(outcome.replies.is_empty());
        assert!(store.last_error().is_some());
    }

    // Zero quotas and limits reject payloads without panicking.
    let zero = Limits {
        max_image_bytes: 0,
        max_dimension: 0,
        max_images: 0,
        max_placements: 0,
        max_payload_bytes: 0,
    };
    let mut store = GraphicsStore::new(zero);
    let outcome = sixel(&mut store, RED_SIXEL, 0, 0);
    assert!(!outcome.changed);
    assert!(store.last_error().is_some());
    let outcome = iterm2(
        &mut store,
        format!("File=:{}", encode_base64(&sample_png())).as_bytes(),
        0,
        0,
    );
    assert!(!outcome.changed);
    assert!(store.last_error().is_some());
    let payload = kitty_rgb("a=T,f=24,s=1,v=1,i=1", &[1, 2, 3]);
    let outcome = kitty(&mut store, &payload, 0, 0);
    assert_eq!(outcome.replies.len(), 1);
    assert!(store.last_error().is_some());
    assert_eq!(store.image_count(), 0);
    assert_eq!(store.placement_count(), 0);
    assert_eq!(store.total_image_bytes(), 0);
}

#[test]
fn sixel_store_matches_decoder_pixels() {
    let mut store = GraphicsStore::new(Limits::default());
    sixel(&mut store, RED_SIXEL, 0, 0);
    let decoded = decode_sixel([0, 0, 0], RED_SIXEL, &Limits::default()).expect("decodes");
    let stored: &RgbaImage = store.image(1).expect("stored image");
    assert_eq!(stored, &decoded);
}

#[test]
fn scroll_shifts_placements_and_reports_changes() {
    let mut store = GraphicsStore::new(Limits::default());
    let payload = kitty_rgb("a=T,f=24,s=1,v=1,i=1", &[1, 2, 3]);
    let outcome = kitty(&mut store, &payload, 3, 2);
    assert!(outcome.changed);
    assert_eq!(store.placements()[0].row, 3);
    assert!(!store.scroll(0));
    assert!(store.scroll(-2));
    assert_eq!(store.placements()[0].row, 1);
    assert!(store.scroll(1));
    assert_eq!(store.placements()[0].row, 2);
}
