// SPDX-License-Identifier: GPL-3.0-or-later

//! Kitty animation frame zlib and PNG payload tests.

use super::encoding::{encode_base64, stored_zlib};
use super::protocol::pixel;
use corvnox_graphics::{KittyAction, Limits};

#[test]
pub(super) fn decodes_frame_payload_formats() {
    let limits = Limits::default();
    let mut decoder = corvnox_graphics::KittyDecoder::new();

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
