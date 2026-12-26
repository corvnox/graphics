// SPDX-License-Identifier: GPL-3.0-or-later

//! Public API tests for the bounded kitty graphics decoder.

use corvnox_graphics::{
    KittyAction, KittyDecoder, KittyDelete, KittyOutcome, KittyPlacement, Limits, RgbaImage,
};

const ESC_G: &[u8] = b"\x1b_G";
const ST: &[u8] = b"\x1b\\";

fn encode_base64(data: &[u8]) -> Vec<u8> {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut output = Vec::new();
    for chunk in data.chunks(3) {
        let first = chunk[0];
        let second = chunk.get(1).copied().unwrap_or(0);
        let third = chunk.get(2).copied().unwrap_or(0);
        output.push(TABLE[usize::from(first >> 2)]);
        output.push(TABLE[usize::from(((first & 0x03) << 4) | (second >> 4))]);
        if chunk.len() > 1 {
            output.push(TABLE[usize::from(((second & 0x0F) << 2) | (third >> 6))]);
        } else {
            output.push(b'=');
        }
        if chunk.len() > 2 {
            output.push(TABLE[usize::from(third & 0x3F)]);
        } else {
            output.push(b'=');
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

/// Encodes `data` as a zlib stream of stored DEFLATE blocks.
fn stored_zlib(data: &[u8]) -> Vec<u8> {
    let mut out = vec![0x78, 0x01];
    if data.is_empty() {
        out.extend_from_slice(&[0x01, 0x00, 0x00, 0xFF, 0xFF]);
    } else {
        let mut offset = 0usize;
        while offset < data.len() {
            let take = (data.len() - offset).min(65_535);
            let final_block = offset + take == data.len();
            out.push(if final_block { 0x01 } else { 0x00 });
            let length = u16::try_from(take).expect("stored block length");
            out.extend_from_slice(&length.to_le_bytes());
            out.extend_from_slice(&(!length).to_le_bytes());
            out.extend_from_slice(&data[offset..offset + take]);
            offset += take;
        }
    }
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

fn png_chunk(kind: &[u8; 4], data: &[u8]) -> Vec<u8> {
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

/// Builds an unfiltered 8-bit RGBA PNG.
fn rgba_png(width: u32, height: u32, pixels: &[u8]) -> Vec<u8> {
    assert_eq!(
        usize::try_from(width * height * 4).expect("image size"),
        pixels.len()
    );
    let mut ihdr = Vec::with_capacity(13);
    ihdr.extend_from_slice(&width.to_be_bytes());
    ihdr.extend_from_slice(&height.to_be_bytes());
    ihdr.extend_from_slice(&[8, 6, 0, 0, 0]);

    let row_bytes = usize::try_from(width * 4).expect("row bytes");
    let mut scanlines = Vec::new();
    for row in pixels.chunks(row_bytes) {
        scanlines.push(0);
        scanlines.extend_from_slice(row);
    }

    let mut png = vec![0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A];
    png.extend_from_slice(&png_chunk(b"IHDR", &ihdr));
    png.extend_from_slice(&png_chunk(b"IDAT", &stored_zlib(&scanlines)));
    png.extend_from_slice(&png_chunk(b"IEND", &[]));
    png
}

fn control_payload(control: &str, data: &[u8]) -> Vec<u8> {
    let mut payload = control.as_bytes().to_vec();
    payload.push(b';');
    payload.extend_from_slice(data);
    payload
}

fn handle(decoder: &mut KittyDecoder, payload: &[u8], limits: &Limits) -> KittyOutcome {
    decoder.handle(payload, limits, 10, 10)
}

fn expect_ok_reply(id: u32) -> Vec<u8> {
    let mut reply = ESC_G.to_vec();
    reply.extend_from_slice(format!("i={id};OK").as_bytes());
    reply.extend_from_slice(ST);
    reply
}

fn assert_error_reply(reply: &[u8], id: u32) {
    assert!(
        reply.starts_with(ESC_G),
        "reply must start with APC G: {:?}",
        String::from_utf8_lossy(reply)
    );
    assert!(
        reply.ends_with(ST),
        "reply must end with ST: {:?}",
        String::from_utf8_lossy(reply)
    );
    let text = String::from_utf8_lossy(reply);
    let prefix = format!("i={id};E");
    assert!(
        text.contains(&prefix),
        "expected error for id {id}, got {text:?}"
    );
    let code_part = &text[text.find(";E").expect("error marker") + 2..];
    assert!(
        code_part.contains(':'),
        "error reply must be E<code>:<msg>: {text:?}"
    );
}

fn pixel(image: &RgbaImage, x: u32, y: u32) -> [u8; 4] {
    let offset = ((y * image.width + x) * 4) as usize;
    image.pixels[offset..offset + 4]
        .try_into()
        .expect("four channel pixel")
}

#[test]
fn transmits_rgb_and_rgba() {
    let limits = Limits::default();
    let mut decoder = KittyDecoder::new();

    let rgb = [255u8, 0, 0, 0, 255, 0];
    let payload = control_payload("a=t,f=24,s=2,v=1,i=7", &encode_base64(&rgb));
    let outcome = handle(&mut decoder, &payload, &limits);
    assert!(outcome.changed);
    assert_eq!(outcome.replies, vec![expect_ok_reply(7)]);
    assert_eq!(outcome.actions.len(), 1);
    match &outcome.actions[0] {
        KittyAction::Transmit {
            id,
            image,
            placement,
        } => {
            assert_eq!(*id, Some(7));
            assert!(placement.is_none());
            assert_eq!((image.width, image.height), (2, 1));
            assert_eq!(pixel(image, 0, 0), [255, 0, 0, 255]);
            assert_eq!(pixel(image, 1, 0), [0, 255, 0, 255]);
        }
        other => panic!("unexpected action: {other:?}"),
    }

    // f=32 is the default format; i=0 means no id and therefore no OK reply.
    let rgba = [1u8, 2, 3, 4, 5, 6, 7, 8];
    let payload = control_payload("a=t,s=1,v=2,i=0", &encode_base64(&rgba));
    let outcome = handle(&mut decoder, &payload, &limits);
    assert!(outcome.changed);
    assert!(outcome.replies.is_empty());
    match &outcome.actions[0] {
        KittyAction::Transmit {
            id,
            image,
            placement,
        } => {
            assert_eq!(*id, None);
            assert!(placement.is_none());
            assert_eq!((image.width, image.height), (1, 2));
            assert_eq!(pixel(image, 0, 0), [1, 2, 3, 4]);
            assert_eq!(pixel(image, 0, 1), [5, 6, 7, 8]);
        }
        other => panic!("unexpected action: {other:?}"),
    }
}

#[test]
fn transmits_png_and_zlib() {
    let limits = Limits::default();
    let mut decoder = KittyDecoder::new();

    let pixels = [1u8, 2, 3, 4, 5, 6, 7, 8];
    let png = rgba_png(2, 1, &pixels);
    let payload = control_payload("a=t,f=100,i=9", &encode_base64(&png));
    let outcome = handle(&mut decoder, &payload, &limits);
    assert!(outcome.changed);
    assert_eq!(outcome.replies, vec![expect_ok_reply(9)]);
    match &outcome.actions[0] {
        KittyAction::Transmit { id, image, .. } => {
            assert_eq!(*id, Some(9));
            assert_eq!((image.width, image.height), (2, 1));
            assert_eq!(pixel(image, 0, 0), [1, 2, 3, 4]);
            assert_eq!(pixel(image, 1, 0), [5, 6, 7, 8]);
        }
        other => panic!("unexpected action: {other:?}"),
    }

    // RGB compressed with zlib.
    let rgb = [9u8, 8, 7, 6, 5, 4];
    let compressed = stored_zlib(&rgb);
    let payload = control_payload("a=t,f=24,s=2,v=1,o=z,i=10", &encode_base64(&compressed));
    let outcome = handle(&mut decoder, &payload, &limits);
    assert!(outcome.changed);
    assert_eq!(outcome.replies, vec![expect_ok_reply(10)]);
    match &outcome.actions[0] {
        KittyAction::Transmit { image, .. } => {
            assert_eq!((image.width, image.height), (2, 1));
            assert_eq!(pixel(image, 0, 0), [9, 8, 7, 255]);
            assert_eq!(pixel(image, 1, 0), [6, 5, 4, 255]);
        }
        other => panic!("unexpected action: {other:?}"),
    }

    // PNG compressed with zlib.
    let compressed_png = stored_zlib(&png);
    let payload = control_payload("a=t,f=100,o=z,i=11", &encode_base64(&compressed_png));
    let outcome = handle(&mut decoder, &payload, &limits);
    assert!(outcome.changed);
    match &outcome.actions[0] {
        KittyAction::Transmit { image, .. } => {
            assert_eq!((image.width, image.height), (2, 1));
            assert_eq!(pixel(image, 1, 0), [5, 6, 7, 8]);
        }
        other => panic!("unexpected action: {other:?}"),
    }
}

#[test]
fn accumulates_chunks_by_image_id() {
    let limits = Limits::default();
    let mut decoder = KittyDecoder::new();

    let rgb = [10u8, 20, 30, 40, 50, 60];
    let encoded = encode_base64(&rgb);
    assert!(encoded.len() >= 8);
    let split = 4usize;
    let first = control_payload("a=T,f=24,s=2,v=1,i=4,c=2,r=1,m=1", &encoded[..split]);
    let outcome = handle(&mut decoder, &first, &limits);
    assert!(!outcome.changed);
    assert!(outcome.actions.is_empty());
    assert!(outcome.replies.is_empty());

    let second = control_payload("m=1", &encoded[split..split + 4]);
    let outcome = handle(&mut decoder, &second, &limits);
    assert!(!outcome.changed);
    assert!(outcome.actions.is_empty());

    let last = control_payload("m=0", &encoded[split + 4..]);
    let outcome = handle(&mut decoder, &last, &limits);
    assert!(outcome.changed);
    assert_eq!(outcome.replies, vec![expect_ok_reply(4)]);
    match &outcome.actions[0] {
        KittyAction::Transmit {
            id,
            image,
            placement,
        } => {
            assert_eq!(*id, Some(4));
            assert_eq!(pixel(image, 0, 0), [10, 20, 30, 255]);
            assert_eq!(pixel(image, 1, 0), [40, 50, 60, 255]);
            let placement = placement.as_ref().expect("placement for a=T");
            assert_eq!(placement.cols, Some(2));
            assert_eq!(placement.rows, Some(1));
        }
        other => panic!("unexpected action: {other:?}"),
    }

    // Two partial uploads keyed by id; each continuation selects its own id.
    let image_a = encode_base64(&[1u8, 2, 3]);
    let image_b = encode_base64(&[4u8, 5, 6]);
    assert_eq!(image_a.len(), 4);
    assert_eq!(image_b.len(), 4);

    let start_a = control_payload("a=t,f=24,s=1,v=1,i=8,m=1", &image_a[..2]);
    assert!(handle(&mut decoder, &start_a, &limits).actions.is_empty());
    let start_b = control_payload("a=t,f=24,s=1,v=1,i=9,m=1", &image_b[..2]);
    assert!(handle(&mut decoder, &start_b, &limits).actions.is_empty());

    let finish_a = control_payload("i=8,m=0", &image_a[2..]);
    let outcome = handle(&mut decoder, &finish_a, &limits);
    match &outcome.actions[0] {
        KittyAction::Transmit { id, image, .. } => {
            assert_eq!(*id, Some(8));
            assert_eq!(pixel(image, 0, 0), [1, 2, 3, 255]);
        }
        other => panic!("unexpected action: {other:?}"),
    }

    // Active upload is still id 9, so an id-less continuation finishes it.
    let finish_b = control_payload("m=0", &image_b[2..]);
    let outcome = handle(&mut decoder, &finish_b, &limits);
    match &outcome.actions[0] {
        KittyAction::Transmit { id, image, .. } => {
            assert_eq!(*id, Some(9));
            assert_eq!(pixel(image, 0, 0), [4, 5, 6, 255]);
        }
        other => panic!("unexpected action: {other:?}"),
    }
}

#[test]
fn bounds_chunk_accumulation_and_aborts_on_delete() {
    let limits = Limits {
        max_payload_bytes: 8,
        ..Limits::default()
    };
    let mut decoder = KittyDecoder::new();

    let start = control_payload("a=t,f=24,s=1,v=1,i=3,m=1", b"AAAA");
    let outcome = handle(&mut decoder, &start, &limits);
    assert!(outcome.actions.is_empty());
    assert!(outcome.replies.is_empty());

    // 4 + 8 bytes exceeds max_payload_bytes = 8.
    let overflow = control_payload("m=0", b"AAAAAAAA");
    let outcome = handle(&mut decoder, &overflow, &limits);
    assert!(!outcome.changed);
    assert!(outcome.actions.is_empty());
    assert_eq!(outcome.replies.len(), 1);
    assert_error_reply(&outcome.replies[0], 3);
    assert!(String::from_utf8_lossy(&outcome.replies[0]).contains("ENOSPC"));

    // The failed upload was discarded.
    let orphan = control_payload("m=0", b"AAAA");
    let outcome = handle(&mut decoder, &orphan, &limits);
    assert!(outcome.actions.is_empty());
    assert_eq!(outcome.replies.len(), 1);
    assert_error_reply(&outcome.replies[0], 0);

    // A delete command aborts a partially received upload.
    let big_limits = Limits::default();
    let start = control_payload("a=t,f=24,s=1,v=1,i=5,m=1", b"AA");
    assert!(handle(&mut decoder, &start, &big_limits).actions.is_empty());
    let delete = handle(&mut decoder, b"a=d,d=a", &big_limits);
    assert_eq!(
        delete.actions,
        vec![KittyAction::Delete(KittyDelete::AllPlacements)]
    );
    let continuation = control_payload("m=0", b"AA==");
    let outcome = handle(&mut decoder, &continuation, &big_limits);
    assert!(outcome.actions.is_empty());
    assert_eq!(outcome.replies.len(), 1);
    assert_error_reply(&outcome.replies[0], 0);

    // Explicit reset also discards pending chunk state.
    let start = control_payload("a=t,f=24,s=1,v=1,i=6,m=1", b"AA");
    assert!(handle(&mut decoder, &start, &big_limits).actions.is_empty());
    decoder.reset();
    let continuation = control_payload("m=0", b"AA==");
    let outcome = handle(&mut decoder, &continuation, &big_limits);
    assert!(outcome.actions.is_empty());
    assert_eq!(outcome.replies.len(), 1);
    assert_error_reply(&outcome.replies[0], 0);
}

#[test]
fn places_and_transmits_with_placement_geometry() {
    let limits = Limits::default();
    let mut decoder = KittyDecoder::new();

    let outcome = handle(
        &mut decoder,
        b"a=p,i=5,p=9,c=3,r=2,x=1,y=2,X=4,Y=5,z=-1",
        &limits,
    );
    assert!(outcome.changed);
    assert_eq!(outcome.replies, vec![expect_ok_reply(5)]);
    assert_eq!(
        outcome.actions,
        vec![KittyAction::Place {
            image_id: 5,
            placement: KittyPlacement {
                id: Some(9),
                cols: Some(3),
                rows: Some(2),
                x: 1,
                y: 2,
                x_pixel: 4,
                y_pixel: 5,
                z: -1,
            },
        }]
    );

    let rgb = [1u8, 2, 3, 4, 5, 6];
    let payload = control_payload("a=T,f=24,s=2,v=1,i=6,X=3,Y=4,z=2", &encode_base64(&rgb));
    let mut decoder2 = KittyDecoder::new();
    let outcome = decoder2.handle(&payload, &limits, 10, 10);
    assert!(outcome.changed);
    assert_eq!(outcome.replies, vec![expect_ok_reply(6)]);
    match &outcome.actions[0] {
        KittyAction::Transmit {
            id,
            image,
            placement,
        } => {
            assert_eq!(*id, Some(6));
            assert_eq!(image.pixels.len(), 8);
            let placement = placement.as_ref().expect("placement for a=T");
            assert_eq!(
                *placement,
                KittyPlacement {
                    id: None,
                    cols: Some(1),
                    rows: Some(1),
                    x: 0,
                    y: 0,
                    x_pixel: 3,
                    y_pixel: 4,
                    z: 2,
                }
            );
        }
        other => panic!("unexpected action: {other:?}"),
    }

    // Omitted c/r derive from the image size and cell dimensions.
    let rgba = [1u8, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16];
    let payload = control_payload("a=T,s=2,v=2,i=12", &encode_base64(&rgba));
    let mut decoder3 = KittyDecoder::new();
    let outcome = decoder3.handle(&payload, &limits, 1, 1);
    match &outcome.actions[0] {
        KittyAction::Transmit { placement, .. } => {
            let placement = placement.as_ref().expect("placement for a=T");
            assert_eq!(placement.cols, Some(2));
            assert_eq!(placement.rows, Some(2));
        }
        other => panic!("unexpected action: {other:?}"),
    }

    // Missing image id cannot be placed.
    let outcome = handle(&mut decoder, b"a=p,c=2", &limits);
    assert!(!outcome.changed);
    assert!(outcome.actions.is_empty());
    assert_eq!(outcome.replies.len(), 1);
    assert_error_reply(&outcome.replies[0], 0);
}

#[test]
fn deletes_images_and_placements() {
    let limits = Limits::default();
    let mut decoder = KittyDecoder::new();

    let cases: &[(&[u8], KittyDelete, bool)] = &[
        (b"a=d", KittyDelete::AllPlacements, true),
        (b"a=d,d=a", KittyDelete::AllPlacements, true),
        (b"a=d,d=A", KittyDelete::All, true),
        (b"a=d,d=i,i=5", KittyDelete::Image(5), true),
        (b"a=d,d=I,i=6", KittyDelete::Image(6), true),
        (b"a=d,d=i,i=5,p=2", KittyDelete::Placement(2), true),
        (b"a=d,d=p,p=8", KittyDelete::Placement(8), true),
        (b"a=d,d=z,z=-1", KittyDelete::Ignore, false),
        (b"a=d,d=i", KittyDelete::Ignore, false),
    ];

    for (payload, expected, changed) in cases {
        let outcome = handle(&mut decoder, payload, &limits);
        assert_eq!(outcome.actions, vec![KittyAction::Delete(*expected)]);
        assert_eq!(outcome.changed, *changed, "payload {payload:?}");
        assert!(outcome.replies.is_empty());
    }
}

#[test]
fn queries_and_replies() {
    let limits = Limits::default();
    let mut decoder = KittyDecoder::new();

    let outcome = handle(&mut decoder, b"a=q,i=12", &limits);
    assert!(!outcome.changed);
    assert_eq!(outcome.actions, vec![KittyAction::Query { id: Some(12) }]);
    assert_eq!(outcome.replies, vec![expect_ok_reply(12)]);

    let outcome = handle(&mut decoder, b"a=q", &limits);
    assert!(!outcome.changed);
    assert_eq!(outcome.actions, vec![KittyAction::Query { id: None }]);
    assert_eq!(outcome.replies, vec![expect_ok_reply(0)]);

    // A query with valid image data validates it without transmitting.
    let rgb = [1u8, 2, 3];
    let payload = control_payload("a=q,i=31,s=1,v=1,t=d,f=24", &encode_base64(&rgb));
    let outcome = handle(&mut decoder, &payload, &limits);
    assert!(!outcome.changed);
    assert_eq!(outcome.actions, vec![KittyAction::Query { id: Some(31) }]);
    assert_eq!(outcome.replies, vec![expect_ok_reply(31)]);

    // A query with invalid image data reports an error.
    let bad = [1u8, 2, 3, 4];
    let payload = control_payload("a=q,i=32,s=1,v=1,f=24", &encode_base64(&bad));
    let outcome = handle(&mut decoder, &payload, &limits);
    assert!(!outcome.changed);
    assert!(outcome.actions.is_empty());
    assert_eq!(outcome.replies.len(), 1);
    assert_error_reply(&outcome.replies[0], 32);

    // Quiet mode 1 suppresses OK but not errors.
    let outcome = handle(&mut decoder, b"a=q,i=13,q=1", &limits);
    assert!(outcome.replies.is_empty());
    assert_eq!(outcome.actions, vec![KittyAction::Query { id: Some(13) }]);

    let payload = control_payload("a=T,f=24,s=1,v=1,i=14,q=1", b"!!!!");
    let outcome = handle(&mut decoder, &payload, &limits);
    assert_eq!(outcome.replies.len(), 1);
    assert_error_reply(&outcome.replies[0], 14);

    // Quiet mode 2 suppresses everything.
    let payload = control_payload("a=T,f=24,s=1,v=1,i=15,q=2", b"!!!!");
    let outcome = handle(&mut decoder, &payload, &limits);
    assert!(outcome.replies.is_empty());

    let outcome = handle(&mut decoder, b"a=q,i=16,q=2", &limits);
    assert!(outcome.replies.is_empty());
    assert_eq!(outcome.actions, vec![KittyAction::Query { id: Some(16) }]);
}

#[test]
fn reports_bounded_errors_and_ignores_unknown_keys() {
    let limits = Limits::default();
    let mut decoder = KittyDecoder::new();

    // Invalid base64 image payload.
    let payload = control_payload("a=T,f=24,s=1,v=1,i=8", b"!!!!");
    let outcome = handle(&mut decoder, &payload, &limits);
    assert!(!outcome.changed);
    assert!(outcome.actions.is_empty());
    assert_eq!(outcome.replies.len(), 1);
    assert_error_reply(&outcome.replies[0], 8);
    assert!(String::from_utf8_lossy(&outcome.replies[0]).contains("EINVAL"));

    // Wrong raw pixel count.
    let payload = control_payload("a=T,f=24,s=2,v=1,i=8", &encode_base64(&[1, 2, 3]));
    let outcome = handle(&mut decoder, &payload, &limits);
    assert!(outcome.actions.is_empty());
    assert_eq!(outcome.replies.len(), 1);
    assert_error_reply(&outcome.replies[0], 8);

    // Dimension limit.
    let small_dim = Limits {
        max_dimension: 1,
        ..Limits::default()
    };
    let payload = control_payload("a=T,f=24,s=2,v=1,i=8", &encode_base64(&[1; 6]));
    let outcome = handle(&mut decoder, &payload, &small_dim);
    assert!(outcome.actions.is_empty());
    assert_eq!(outcome.replies.len(), 1);
    assert_error_reply(&outcome.replies[0], 8);
    assert!(String::from_utf8_lossy(&outcome.replies[0]).contains("ENOSPC"));

    // Decoded image byte limit.
    let small_bytes = Limits {
        max_image_bytes: 3,
        ..Limits::default()
    };
    let payload = control_payload("a=T,s=1,v=1,i=8", &encode_base64(&[1, 2, 3, 4]));
    let outcome = handle(&mut decoder, &payload, &small_bytes);
    assert!(outcome.actions.is_empty());
    assert_eq!(outcome.replies.len(), 1);
    assert_error_reply(&outcome.replies[0], 8);

    // Payload limit.
    let small_payload = Limits {
        max_payload_bytes: 3,
        ..Limits::default()
    };
    let payload = control_payload("a=T,f=24,s=1,v=1,i=8", &encode_base64(&[1, 2, 3]));
    let outcome = handle(&mut decoder, &payload, &small_payload);
    assert!(outcome.actions.is_empty());
    assert_eq!(outcome.replies.len(), 1);
    assert_error_reply(&outcome.replies[0], 8);

    // Unsupported transmission medium, format, compression and action.
    for (payload, code) in [
        (&b"a=T,t=f,f=100,i=8;AAAA"[..], "EBADF"),
        (&b"a=T,f=8,s=1,v=1,i=8;AAAA"[..], "EINVAL"),
        (&b"a=T,o=x,f=24,s=1,v=1,i=8;AAAA"[..], "EINVAL"),
        (&b"a=f,i=8"[..], "EINVAL"),
    ] {
        let outcome = handle(&mut decoder, payload, &limits);
        assert!(!outcome.changed, "payload {payload:?}");
        assert!(outcome.actions.is_empty(), "payload {payload:?}");
        assert_eq!(outcome.replies.len(), 1, "payload {payload:?}");
        assert_error_reply(&outcome.replies[0], 8);
        assert!(
            String::from_utf8_lossy(&outcome.replies[0]).contains(code),
            "expected {code} for {:?}",
            String::from_utf8_lossy(payload)
        );
    }

    // Malformed control data and invalid numbers.
    for payload in [
        &b"a=T,bad"[..],
        &b"a=T,i=-1,s=1,v=1;AAAA"[..],
        &b"a=T,i=4294967296,s=1,v=1;AAAA"[..],
        &b"a=T,i=abc,s=1,v=1;AAAA"[..],
        &b"a=T,m=2;AAAA"[..],
        &b"a=T,q=9,i=1;AAAA"[..],
    ] {
        let outcome = handle(&mut decoder, payload, &limits);
        assert!(outcome.actions.is_empty(), "payload {payload:?}");
        assert_eq!(outcome.replies.len(), 1, "payload {payload:?}");
        assert_error_reply(&outcome.replies[0], 0);
    }

    // Unknown keys are ignored, including feature-query keys.
    let outcome = handle(
        &mut decoder,
        b"a=p,i=3,p=4,c=2,r=1,w=100,h=50,U=1,N=1,e=T,zz=1",
        &limits,
    );
    assert!(outcome.changed);
    assert_eq!(
        outcome.actions,
        vec![KittyAction::Place {
            image_id: 3,
            placement: KittyPlacement {
                id: Some(4),
                cols: Some(2),
                rows: Some(1),
                x: 0,
                y: 0,
                x_pixel: 0,
                y_pixel: 0,
                z: 0,
            },
        }]
    );
    assert_eq!(outcome.replies, vec![expect_ok_reply(3)]);
}

#[test]
fn handles_leading_g_and_unsigned_ids() {
    let limits = Limits::default();
    let mut decoder = KittyDecoder::new();

    let rgb = [10u8, 20, 30];
    let payload = control_payload("Ga=T,f=24,s=1,v=1,i=4294967295", &encode_base64(&rgb));
    let outcome = handle(&mut decoder, &payload, &limits);
    assert!(outcome.changed);
    assert_eq!(outcome.replies, vec![expect_ok_reply(u32::MAX)]);
    match &outcome.actions[0] {
        KittyAction::Transmit {
            id,
            image,
            placement,
        } => {
            assert_eq!(*id, Some(u32::MAX));
            assert_eq!(pixel(image, 0, 0), [10, 20, 30, 255]);
            assert!(placement.is_some());
        }
        other => panic!("unexpected action: {other:?}"),
    }

    // Leading G is optional on every payload form, including queries.
    let outcome = handle(&mut decoder, b"Ga=q,i=77", &limits);
    assert_eq!(outcome.actions, vec![KittyAction::Query { id: Some(77) }]);
    assert_eq!(outcome.replies, vec![expect_ok_reply(77)]);

    // Leading G on a chunked continuation as well.
    let rgb = [1u8, 2, 3, 4, 5, 6];
    let encoded = encode_base64(&rgb);
    let first = control_payload("Ga=T,f=24,s=2,v=1,i=21,m=1", &encoded[..4]);
    assert!(handle(&mut decoder, &first, &limits).actions.is_empty());
    let last = control_payload("Gm=0", &encoded[4..]);
    let outcome = handle(&mut decoder, &last, &limits);
    match &outcome.actions[0] {
        KittyAction::Transmit { id, image, .. } => {
            assert_eq!(*id, Some(21));
            assert_eq!(pixel(image, 1, 0), [4, 5, 6, 255]);
        }
        other => panic!("unexpected action: {other:?}"),
    }

    // Zero id is treated as absent, not as an error.
    let payload = control_payload("a=t,f=24,s=1,v=1,i=0", &encode_base64(&rgb[..3]));
    let outcome = handle(&mut decoder, &payload, &limits);
    assert!(outcome.replies.is_empty());
    match &outcome.actions[0] {
        KittyAction::Transmit { id, .. } => assert_eq!(*id, None),
        other => panic!("unexpected action: {other:?}"),
    }

    // Negative ids are rejected as malformed control data.
    let payload = control_payload("a=t,f=24,s=1,v=1,i=-1", &encode_base64(&rgb[..3]));
    let outcome = handle(&mut decoder, &payload, &limits);
    assert!(outcome.actions.is_empty());
    assert_eq!(outcome.replies.len(), 1);
    assert_error_reply(&outcome.replies[0], 0);
}
