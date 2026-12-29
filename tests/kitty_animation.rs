// SPDX-License-Identifier: GPL-3.0-or-later

//! Kitty animation, compose, frame-selection and quota tests.

use corvnox_graphics::{
    AnimationLimits, AnimationState, GraphicsPayload, GraphicsStore, KittyAction, Limits, RgbaImage,
};

const ESC_G: &[u8] = b"\x1b_G";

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

fn kitty(
    store: &mut GraphicsStore,
    control: &str,
    data: &[u8],
    row: u32,
    col: u32,
) -> corvnox_graphics::GraphicsOutcome {
    let mut payload = control.as_bytes().to_vec();
    payload.push(b';');
    payload.extend_from_slice(&encode_base64(data));
    store.handle(GraphicsPayload::Kitty {
        payload: &payload,
        row,
        col,
    })
}

fn kitty_raw(
    store: &mut GraphicsStore,
    payload: &[u8],
    row: u32,
    col: u32,
) -> corvnox_graphics::GraphicsOutcome {
    store.handle(GraphicsPayload::Kitty { payload, row, col })
}

fn decoder_raw(
    decoder: &mut corvnox_graphics::KittyDecoder,
    payload: &[u8],
    limits: &Limits,
) -> corvnox_graphics::KittyOutcome {
    decoder.handle(payload, limits, 1, 1)
}

fn pixel(image: &RgbaImage, x: u32, y: u32) -> [u8; 4] {
    let offset = ((y * image.width + x) * 4) as usize;
    image.pixels[offset..offset + 4]
        .try_into()
        .expect("four channel pixel")
}

fn solid_rgba(width: u32, height: u32, color: [u8; 4]) -> Vec<u8> {
    let count = (width * height) as usize;
    let mut pixels = Vec::with_capacity(count * 4);
    for _ in 0..count {
        pixels.extend_from_slice(&color);
    }
    pixels
}

fn reply_text(reply: &[u8]) -> String {
    String::from_utf8_lossy(reply).into_owned()
}

fn has_reply(outcome: &corvnox_graphics::GraphicsOutcome, needle: &str) -> bool {
    outcome
        .replies
        .iter()
        .any(|reply| reply_text(reply).contains(needle))
}

#[test]
fn decodes_frame_actions_raw_chunked_png_and_zlib() {
    let limits = Limits::default();
    let mut decoder = corvnox_graphics::KittyDecoder::new();

    // Root image 2x1 RGBA.
    let root = solid_rgba(2, 1, [10, 0, 0, 255]);
    let payload = b"a=t,f=32,s=2,v=1,i=1;".to_vec();
    let mut payload = payload;
    payload.extend_from_slice(&encode_base64(&root));
    let outcome = decoder.handle(&payload, &limits, 1, 1);
    assert_eq!(outcome.actions.len(), 1);

    // Frame 2 raw RGB, chunked across two chunks with a=f markers.
    let rgb = [0u8, 255, 0, 0, 0, 255];
    let encoded = encode_base64(&rgb);
    let split = 4usize;
    let mut first = b"a=f,i=1,f=24,s=2,v=1,m=1;".to_vec();
    first.extend_from_slice(&encoded[..split]);
    let outcome = decoder.handle(&first, &limits, 1, 1);
    assert!(outcome.actions.is_empty());
    let mut last = b"a=f,m=0;".to_vec();
    last.extend_from_slice(&encoded[split..]);
    let outcome = decoder.handle(&last, &limits, 1, 1);
    assert!(outcome.changed);
    assert_eq!(reply_text(&outcome.replies[0]), "\x1b_Gi=1;OK\x1b\\");
    match &outcome.actions[0] {
        KittyAction::Frame { image_id, frame } => {
            assert_eq!(*image_id, 1);
            assert_eq!(frame.number, None);
            assert_eq!(frame.base_frame, None);
            assert_eq!((frame.x, frame.y), (0, 0));
            assert_eq!((frame.image.width, frame.image.height), (2, 1));
            assert_eq!(pixel(&frame.image, 0, 0), [0, 255, 0, 255]);
            assert_eq!(pixel(&frame.image, 1, 0), [0, 0, 255, 255]);
        }
        other => panic!("unexpected action: {other:?}"),
    }

    // Frame fields: base frame, edit target, rectangle, overwrite, background,
    // gap, transient hint and rounded alpha.
    let rgba = [0u8, 255, 0, 128];
    let mut payload = b"a=f,i=1,f=32,s=1,v=1,x=1,y=0,c=2,X=1,Y=4278190335,z=75,N=1;".to_vec();
    payload.extend_from_slice(&encode_base64(&rgba));
    let outcome = decoder.handle(&payload, &limits, 1, 1);
    match &outcome.actions[0] {
        KittyAction::Frame { frame, .. } => {
            assert_eq!(frame.base_frame, Some(2));
            assert_eq!(frame.number, None);
            assert_eq!((frame.x, frame.y), (1, 0));
            assert!(frame.overwrite);
            assert_eq!(frame.background, 0xFF00_00FF);
            assert_eq!(frame.gap_ms, Some(75));
            assert!(frame.transient);
            assert_eq!(frame.image.pixels, rgba);
        }
        other => panic!("unexpected action: {other:?}"),
    }

    // Editing an existing frame uses r and negative gap marks gapless.
    let mut payload = b"a=f,i=1,f=32,s=1,v=1,x=0,y=0,r=2,z=-1;".to_vec();
    payload.extend_from_slice(&encode_base64(&[1, 2, 3, 4]));
    let outcome = decoder.handle(&payload, &limits, 1, 1);
    match &outcome.actions[0] {
        KittyAction::Frame { frame, .. } => {
            assert_eq!(frame.number, Some(2));
            assert_eq!(frame.gap_ms, Some(-1));
        }
        other => panic!("unexpected action: {other:?}"),
    }

    // Zlib-compressed frame payload.
    let compressed = stored_zlib(&[9, 8, 7, 6, 5, 4]);
    let mut payload = b"a=f,i=1,f=24,s=2,v=1,o=z;".to_vec();
    payload.extend_from_slice(&encode_base64(&compressed));
    let outcome = decoder.handle(&payload, &limits, 1, 1);
    match &outcome.actions[0] {
        KittyAction::Frame { frame, .. } => {
            assert_eq!(frame.image.pixels, vec![9, 8, 7, 255, 6, 5, 4, 255]);
        }
        other => panic!("unexpected action: {other:?}"),
    }

    // PNG frame payload uses the PNG dimensions.
    let png = {
        // 1x1 RGBA PNG built with stored zlib.
        let crc = |bytes: &[u8]| {
            let mut crc = 0xFFFF_FFFFu32;
            for &byte in bytes {
                crc ^= u32::from(byte);
                for _ in 0..8 {
                    crc = if crc & 1 != 0 {
                        0xEDB8_8320 ^ (crc >> 1)
                    } else {
                        crc >> 1
                    };
                }
            }
            crc ^ 0xFFFF_FFFF
        };
        let chunk = |kind: &[u8; 4], data: &[u8]| {
            let mut out = Vec::new();
            out.extend_from_slice(&u32::try_from(data.len()).unwrap().to_be_bytes());
            out.extend_from_slice(kind);
            out.extend_from_slice(data);
            out.extend_from_slice(&crc(&out[4..]).to_be_bytes());
            out
        };
        let mut ihdr = Vec::new();
        ihdr.extend_from_slice(&1u32.to_be_bytes());
        ihdr.extend_from_slice(&1u32.to_be_bytes());
        ihdr.extend_from_slice(&[8, 6, 0, 0, 0]);
        let scanline = [0u8, 7, 6, 5, 4];
        let mut png = vec![0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A];
        png.extend_from_slice(&chunk(b"IHDR", &ihdr));
        png.extend_from_slice(&chunk(b"IDAT", &stored_zlib(&scanline)));
        png.extend_from_slice(&chunk(b"IEND", &[]));
        png
    };
    let mut payload = b"a=f,i=1,f=100;".to_vec();
    payload.extend_from_slice(&encode_base64(&png));
    let outcome = decoder.handle(&payload, &limits, 1, 1);
    match &outcome.actions[0] {
        KittyAction::Frame { frame, .. } => {
            assert_eq!((frame.image.width, frame.image.height), (1, 1));
            assert_eq!(pixel(&frame.image, 0, 0), [7, 6, 5, 4]);
        }
        other => panic!("unexpected action: {other:?}"),
    }
}

#[test]
fn ticks_frames_deterministically_and_exposes_image_frame() {
    let mut store = GraphicsStore::new(Limits::default());
    store.set_cell_size(1, 1);
    let red = solid_rgba(2, 2, [200, 0, 0, 255]);
    let green = solid_rgba(2, 2, [0, 200, 0, 255]);
    let blue = solid_rgba(2, 2, [0, 0, 200, 255]);

    let out = kitty(&mut store, "a=t,f=32,s=2,v=2,i=1", &red, 0, 0);
    assert!(out.changed);
    assert!(store.last_error().is_none());
    let out = kitty(&mut store, "a=f,i=1,f=32,s=2,v=2,z=100", &green, 0, 0);
    assert!(reply_text(&out.replies[0]).contains("OK"));
    let out = kitty(&mut store, "a=f,i=1,f=32,s=2,v=2,z=50", &blue, 0, 0);
    assert!(reply_text(&out.replies[0]).contains("OK"));

    assert_eq!(store.animation_frame_count(1), Some(3));
    assert_eq!(store.current_frame_number(1), Some(1));
    assert_eq!(store.animation_state(1), Some(AnimationState::Stopped));
    assert_eq!(store.total_frame_count(), 3);
    assert_eq!(store.total_image_bytes(), 3 * 16);
    assert_eq!(store.total_animation_bytes(), 2 * 16);
    assert_eq!(pixel(store.image(1).unwrap(), 0, 0), [200, 0, 0, 255]);

    // Set the root frame gap and start looping playback (s=3).
    let out = kitty(&mut store, "a=a,i=1,r=1,z=100", &[], 0, 0);
    assert!(reply_text(&out.replies[0]).contains("OK"));
    let out = kitty(&mut store, "a=a,i=1,s=3", &[], 0, 0);
    assert!(reply_text(&out.replies[0]).contains("OK"));
    assert_eq!(store.animation_state(1), Some(AnimationState::Running));

    // Frame 1 (red) holds for 100ms.
    assert!(!store.tick_ms(0));
    assert!(!store.tick_ms(50));
    assert!(!store.tick_ms(49));
    assert_eq!(pixel(store.image(1).unwrap(), 0, 0), [200, 0, 0, 255]);
    assert!(store.tick_ms(1));
    assert_eq!(store.current_frame_number(1), Some(2));
    assert_eq!(pixel(store.image(1).unwrap(), 0, 0), [0, 200, 0, 255]);

    // Frame 2 (green) holds for 100ms, then frame 3 (blue) for 50ms.
    assert!(store.tick_ms(100));
    assert_eq!(store.current_frame_number(1), Some(3));
    assert_eq!(pixel(store.image(1).unwrap(), 0, 0), [0, 0, 200, 255]);
    assert!(store.tick_ms(50));
    assert_eq!(store.current_frame_number(1), Some(1));
    assert_eq!(pixel(store.image(1).unwrap(), 0, 0), [200, 0, 0, 255]);

    // advance_animation is an alias for tick_ms.
    assert!(!store.advance_animation(10));
    assert_eq!(store.current_frame_number(1), Some(1));

    // Stateless time-based selection cycles gaps from frame 1 at t=0.
    assert_eq!(
        pixel(store.image_frame(1, 0).unwrap(), 0, 0),
        [200, 0, 0, 255]
    );
    assert_eq!(
        pixel(store.image_frame(1, 99).unwrap(), 0, 0),
        [200, 0, 0, 255]
    );
    assert_eq!(
        pixel(store.image_frame(1, 100).unwrap(), 0, 0),
        [0, 200, 0, 255]
    );
    assert_eq!(
        pixel(store.image_frame(1, 199).unwrap(), 0, 0),
        [0, 200, 0, 255]
    );
    assert_eq!(
        pixel(store.image_frame(1, 200).unwrap(), 0, 0),
        [0, 0, 200, 255]
    );
    assert_eq!(
        pixel(store.image_frame(1, 250).unwrap(), 0, 0),
        [200, 0, 0, 255]
    );
    assert_eq!(
        pixel(store.image_frame(1, 350).unwrap(), 0, 0),
        [0, 200, 0, 255]
    );
    assert!(store.image_frame(999, 0).is_none());
}

#[test]
fn loading_mode_finite_loops_and_stop() {
    let mut store = GraphicsStore::new(Limits::default());
    let red = solid_rgba(1, 1, [255, 0, 0, 255]);
    let green = solid_rgba(1, 1, [0, 255, 0, 255]);
    let blue = solid_rgba(1, 1, [0, 0, 255, 255]);
    kitty(&mut store, "a=t,f=32,s=1,v=1,i=1", &red, 0, 0);
    kitty(&mut store, "a=a,i=1,r=1,z=30", &[], 0, 0);
    kitty(&mut store, "a=f,i=1,f=32,s=1,v=1,z=30", &green, 0, 0);
    kitty(&mut store, "a=a,i=1,s=2", &[], 0, 0);
    assert_eq!(store.animation_state(1), Some(AnimationState::Loading));

    assert!(store.tick_ms(30));
    assert_eq!(store.current_frame_number(1), Some(2));
    assert!(!store.tick_ms(60));
    assert_eq!(store.current_frame_number(1), Some(2));
    assert_eq!(store.animation_state(1), Some(AnimationState::Loading));

    // New frames arrive and playback continues in loading mode.
    kitty(&mut store, "a=f,i=1,f=32,s=1,v=1,z=30", &blue, 0, 0);
    assert!(store.tick_ms(30));
    assert_eq!(store.current_frame_number(1), Some(3));
    assert!(!store.tick_ms(30));
    assert_eq!(store.current_frame_number(1), Some(3));

    // Finite loops: v=2 means loop once (two full passes), then stop.
    let mut store = GraphicsStore::new(Limits::default());
    kitty(&mut store, "a=t,f=32,s=1,v=1,i=1", &red, 0, 0);
    kitty(&mut store, "a=a,i=1,r=1,z=10", &[], 0, 0);
    kitty(&mut store, "a=f,i=1,f=32,s=1,v=1,z=10", &green, 0, 0);
    kitty(&mut store, "a=a,i=1,s=3,v=2", &[], 0, 0);
    assert!(store.tick_ms(10));
    assert_eq!(store.current_frame_number(1), Some(2));
    assert!(store.tick_ms(10));
    assert_eq!(store.current_frame_number(1), Some(1));
    assert!(store.tick_ms(10));
    assert_eq!(store.current_frame_number(1), Some(2));
    assert!(!store.tick_ms(10));
    assert_eq!(store.animation_state(1), Some(AnimationState::Stopped));
    assert_eq!(store.current_frame_number(1), Some(2));

    // Stopping resets playback; generic tick does nothing.
    kitty(&mut store, "a=a,i=1,c=1", &[], 0, 0);
    assert_eq!(store.current_frame_number(1), Some(1));
    kitty(&mut store, "a=a,i=1,s=1", &[], 0, 0);
    assert_eq!(store.animation_state(1), Some(AnimationState::Stopped));
    assert!(!store.tick_ms(1000));
    assert_eq!(store.current_frame_number(1), Some(1));
}

#[test]
fn composes_and_edits_frames_with_background_and_alpha() {
    let mut store = GraphicsStore::new(Limits::default());
    let red = solid_rgba(4, 4, [100, 0, 0, 255]);
    let blue = solid_rgba(4, 4, [0, 0, 255, 255]);
    kitty(&mut store, "a=t,f=32,s=4,v=4,i=1", &red, 0, 0);
    kitty(&mut store, "a=f,i=1,f=32,s=4,v=4,z=10", &blue, 0, 0);

    // Compose 2x2 from root (1) at (1,1) onto frame 2 at (2,2), overwrite.
    let out = kitty(
        &mut store,
        "a=c,i=1,r=1,c=2,w=2,h=2,X=1,Y=1,x=2,y=2,C=1",
        &[],
        0,
        0,
    );
    assert!(reply_text(&out.replies[0]).contains("OK"));
    kitty(&mut store, "a=a,i=1,c=2", &[], 0, 0);
    let frame2 = store.image(1).expect("frame 2").clone();
    assert_eq!(pixel(&frame2, 0, 0), [0, 0, 255, 255]);
    assert_eq!(pixel(&frame2, 2, 2), [100, 0, 0, 255]);
    assert_eq!(pixel(&frame2, 3, 3), [100, 0, 0, 255]);
    assert_eq!(pixel(&frame2, 1, 1), [0, 0, 255, 255]);

    // Edit frame 2 rectangle with an opaque white pixel (overwrite).
    let out = kitty(
        &mut store,
        "a=f,i=1,r=2,x=0,y=0,f=32,s=1,v=1,X=1",
        &[255, 255, 255, 255],
        0,
        0,
    );
    assert!(reply_text(&out.replies[0]).contains("OK"));
    let frame2 = store.image(1).expect("frame 2").clone();
    assert_eq!(pixel(&frame2, 0, 0), [255, 255, 255, 255]);

    // Same-frame overlapping compose is rejected with EINVAL.
    let out = kitty(
        &mut store,
        "a=c,i=1,r=2,c=2,w=2,h=2,X=0,Y=0,x=1,y=1",
        &[],
        0,
        0,
    );
    assert!(has_reply(&out, "EINVAL"));
    assert!(store.last_error().is_some());

    // Out-of-bounds compose and missing frames are rejected.
    let out = kitty(
        &mut store,
        "a=c,i=1,r=1,c=2,w=4,h=4,X=1,Y=1,x=0,y=0",
        &[],
        0,
        0,
    );
    assert!(has_reply(&out, "EINVAL"));
    let out = kitty(&mut store, "a=c,i=1,r=9,c=2", &[], 0, 0);
    assert!(has_reply(&out, "ENOENT"));
    let out = kitty(&mut store, "a=f,i=404,f=32,s=1,v=1", &[1, 2, 3, 4], 0, 0);
    assert!(has_reply(&out, "ENOENT"));

    // Background color 0xRRGGBBAA fills pixels outside the frame rectangle.
    let mut store = GraphicsStore::new(Limits::default());
    kitty(
        &mut store,
        "a=t,f=32,s=2,v=1,i=2",
        &[9, 9, 9, 255, 9, 9, 9, 255],
        0,
        0,
    );
    let out = kitty(
        &mut store,
        "a=f,i=2,f=32,s=1,v=1,x=0,y=0,Y=287454020",
        &[255, 255, 255, 255],
        0,
        0,
    );
    assert!(reply_text(&out.replies[0]).contains("OK"));
    kitty(&mut store, "a=a,i=2,c=2", &[], 0, 0);
    let frame2 = store.image(2).expect("background frame").clone();
    assert_eq!(pixel(&frame2, 0, 0), [255, 255, 255, 255]);
    assert_eq!(pixel(&frame2, 1, 0), [0x11, 0x22, 0x33, 0x44]);

    // Semi-transparent source alpha blended onto a transparent background
    // preserves color and alpha.
    let mut store = GraphicsStore::new(Limits::default());
    kitty(&mut store, "a=t,f=32,s=1,v=1,i=3", &[0, 0, 0, 255], 0, 0);
    kitty(
        &mut store,
        "a=f,i=3,f=32,s=1,v=1",
        &[200, 100, 50, 128],
        0,
        0,
    );
    kitty(&mut store, "a=a,i=3,c=2", &[], 0, 0);
    assert_eq!(pixel(store.image(3).unwrap(), 0, 0), [200, 100, 50, 128]);

    // Root frame can be edited (r=1) and invalid rectangles are rejected.
    let out = kitty(
        &mut store,
        "a=f,i=3,r=1,x=0,y=0,f=32,s=1,v=1,X=1",
        &[1, 2, 3, 4],
        0,
        0,
    );
    assert!(reply_text(&out.replies[0]).contains("OK"));
    kitty(&mut store, "a=a,i=3,c=1", &[], 0, 0);
    assert_eq!(pixel(store.image(3).unwrap(), 0, 0), [1, 2, 3, 4]);
    let out = kitty(
        &mut store,
        "a=f,i=3,x=1,y=0,f=32,s=1,v=1",
        &[1, 2, 3, 4],
        0,
        0,
    );
    assert!(has_reply(&out, "EINVAL"));
    assert_eq!(store.animation_frame_count(3), Some(2));
}

#[test]
fn hostile_frame_quotas_chunks_dimensions_and_zlib_are_bounded() {
    let limits = Limits::default();
    let mut decoder = corvnox_graphics::KittyDecoder::new();

    // Huge dimensions are rejected before allocation.
    let out = decoder_raw(
        &mut decoder,
        b"a=f,i=1,f=24,s=4294967295,v=4294967295;AAAA",
        &limits,
    );
    assert!(out.actions.is_empty());
    assert!(
        out.replies
            .iter()
            .any(|reply| reply_text(reply).contains("EINVAL")
                || reply_text(reply).contains("ENOSPC"))
    );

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

    // Per-image frame quota plus total-frame, animation-byte and image-byte
    // quotas reject frame floods without leaking accounting.
    let mut limited = GraphicsStore::new(Limits {
        max_image_bytes: 32,
        ..Limits::default()
    });
    limited.set_animation_limits(AnimationLimits {
        max_frames: 4,
        max_total_frames: 4,
        max_animation_bytes: 12,
        max_duration_ms: 1000,
        max_frame_gap_ms: 500,
        max_relative_depth: 4,
    });
    kitty(&mut limited, "a=t,f=32,s=1,v=1,i=1", &[1, 1, 1, 1], 0, 0);
    assert_eq!(limited.total_frame_count(), 1);
    for expected in 2..=4 {
        let out = kitty(
            &mut limited,
            "a=f,i=1,f=32,s=1,v=1,z=10",
            &[expected, 0, 0, 255],
            0,
            0,
        );
        assert!(reply_text(&out.replies[0]).contains("OK"));
        assert_eq!(limited.animation_frame_count(1), Some(expected as usize));
    }
    // Frame count quota (max_frames=4 including root).
    let out = kitty(
        &mut limited,
        "a=f,i=1,f=32,s=1,v=1,z=10",
        &[9, 9, 9, 9],
        0,
        0,
    );
    assert!(has_reply(&out, "ENOSPC"));
    assert_eq!(limited.animation_frame_count(1), Some(4));
    assert_eq!(limited.total_frame_count(), 4);
    assert_eq!(limited.total_animation_bytes(), 12);

    // Frame flood loop stays bounded and never panics.
    let mut flood = GraphicsStore::new(Limits::default());
    flood.set_animation_limits(AnimationLimits {
        max_frames: 8,
        ..AnimationLimits::default()
    });
    kitty(&mut flood, "a=t,f=32,s=1,v=1,i=1", &[0, 0, 0, 255], 0, 0);
    let mut rejected = 0usize;
    for index in 0..200u32 {
        let out = kitty(
            &mut flood,
            "a=f,i=1,f=32,s=1,v=1,z=10",
            &[index as u8, 1, 2, 3],
            0,
            0,
        );
        if has_reply(&out, "ENOSPC") {
            rejected += 1;
        }
    }
    assert_eq!(flood.animation_frame_count(1), Some(8));
    assert_eq!(rejected, 200 - 7);
    assert!(flood.total_image_bytes() <= Limits::default().max_image_bytes);

    // Duration and gap quotas apply to controls and new frames.
    let mut timed = GraphicsStore::new(Limits::default());
    timed.set_animation_limits(AnimationLimits {
        max_frames: 16,
        max_total_frames: 16,
        max_animation_bytes: 4096,
        max_duration_ms: 100,
        max_frame_gap_ms: 80,
        max_relative_depth: 4,
    });
    kitty(&mut timed, "a=t,f=32,s=1,v=1,i=1", &[0, 0, 0, 255], 0, 0);
    let out = kitty(
        &mut timed,
        "a=f,i=1,f=32,s=1,v=1,z=60",
        &[1, 0, 0, 255],
        0,
        0,
    );
    assert!(reply_text(&out.replies[0]).contains("OK"));
    let out = kitty(&mut timed, "a=a,i=1,r=1,z=50", &[], 0, 0);
    assert!(has_reply(&out, "ENOSPC"));
    let out = kitty(&mut timed, "a=a,i=1,r=1,z=100", &[], 0, 0);
    assert!(has_reply(&out, "ENOSPC"));
    let out = kitty(
        &mut timed,
        "a=f,i=1,f=32,s=1,v=1,z=50",
        &[2, 0, 0, 255],
        0,
        0,
    );
    assert!(has_reply(&out, "ENOSPC"));
    let out = kitty(&mut timed, "a=a,i=1,s=9", &[], 0, 0);
    assert!(has_reply(&out, "EINVAL"));
    let out = kitty(&mut timed, "a=a,i=1,c=99", &[], 0, 0);
    assert!(has_reply(&out, "ENOENT"));

    // Default gap exceeding a tiny per-frame gap limit is rejected.
    let mut tiny_gap = GraphicsStore::new(Limits::default());
    tiny_gap.set_animation_limits(AnimationLimits {
        max_frame_gap_ms: 10,
        ..AnimationLimits::default()
    });
    kitty(&mut tiny_gap, "a=t,f=32,s=1,v=1,i=1", &[0, 0, 0, 255], 0, 0);
    let out = kitty(&mut tiny_gap, "a=f,i=1,f=32,s=1,v=1", &[1, 0, 0, 255], 0, 0);
    assert!(has_reply(&out, "ENOSPC"));
    assert_eq!(tiny_gap.animation_frame_count(1), Some(1));

    // Image-byte quota and total-frame quota reject additional frames.
    let mut byte_limited = GraphicsStore::new(Limits {
        max_image_bytes: 6,
        ..Limits::default()
    });
    kitty(
        &mut byte_limited,
        "a=t,f=32,s=1,v=1,i=1",
        &[0, 0, 0, 255],
        0,
        0,
    );
    let out = kitty(
        &mut byte_limited,
        "a=f,i=1,f=32,s=1,v=1,z=1",
        &[1, 0, 0, 255],
        0,
        0,
    );
    assert!(has_reply(&out, "ENOSPC"));
    assert_eq!(byte_limited.total_image_bytes(), 4);
    assert_eq!(byte_limited.total_frame_count(), 1);

    let mut total_limited = GraphicsStore::new(Limits::default());
    total_limited.set_animation_limits(AnimationLimits {
        max_total_frames: 1,
        ..AnimationLimits::default()
    });
    kitty(
        &mut total_limited,
        "a=t,f=32,s=1,v=1,i=1",
        &[0, 0, 0, 255],
        0,
        0,
    );
    let out = kitty(
        &mut total_limited,
        "a=f,i=1,f=32,s=1,v=1,z=1",
        &[1, 0, 0, 255],
        0,
        0,
    );
    assert!(has_reply(&out, "ENOSPC"));
    assert_eq!(total_limited.animation_frame_count(1), Some(1));

    // Gapless frame chains and huge elapsed ticks stay bounded.
    let mut gapless = GraphicsStore::new(Limits::default());
    kitty(&mut gapless, "a=t,f=32,s=1,v=1,i=1", &[0, 0, 0, 255], 0, 0);
    kitty(
        &mut gapless,
        "a=f,i=1,f=32,s=1,v=1,z=-1",
        &[1, 0, 0, 255],
        0,
        0,
    );
    kitty(
        &mut gapless,
        "a=f,i=1,f=32,s=1,v=1,z=-1",
        &[2, 0, 0, 255],
        0,
        0,
    );
    kitty(&mut gapless, "a=a,i=1,s=3", &[], 0, 0);
    let _ = gapless.tick_ms(u64::MAX);
    assert!(gapless.current_frame_number(1).is_some());
    assert!(gapless.image_frame(1, u64::MAX).is_some());

    // Frame with missing image id and negative frame offset report errors.
    let out = decoder_raw(&mut decoder, b"a=f,f=32,s=1,v=1;AAAA", &limits);
    assert!(
        out.replies
            .iter()
            .any(|reply| reply_text(reply).contains("EINVAL"))
    );
    let out = decoder_raw(&mut decoder, b"a=f,i=1,f=32,s=1,v=1,x=-1;AAAA", &limits);
    assert!(
        out.replies
            .iter()
            .any(|reply| reply_text(reply).contains("EINVAL"))
    );
    assert!(out.replies[0].starts_with(ESC_G));
}
