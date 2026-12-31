// SPDX-License-Identifier: GPL-3.0-or-later

//! Kitty animation frame decoding and option tests.

use super::encoding::encode_base64;
use super::protocol::{pixel, reply_text, solid_rgba};
use corvnox_graphics::{KittyAction, Limits};

#[test]
pub(super) fn decodes_frame_actions_raw_chunked_png_and_zlib() {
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
}
