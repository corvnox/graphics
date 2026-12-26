// SPDX-License-Identifier: GPL-3.0-or-later

//! Public API tests for the base graphics types and Base64 decoder.

use corvnox_graphics::{GraphicsError, Limits, RgbaImage, decode_base64};

#[test]
fn error_new_message_display_and_traits() {
    let error = GraphicsError::new("boom");
    assert_eq!(error.message(), "boom");
    assert_eq!(error.to_string(), "boom");
    assert_eq!(error.clone(), error);

    let debug = format!("{error:?}");
    assert!(debug.contains("boom"));

    let owned = GraphicsError::new(String::from("owned"));
    assert_eq!(owned, GraphicsError::new("owned"));
    assert_ne!(owned, error);

    fn assert_error<E: core::error::Error + Send + Sync + 'static>() {}
    assert_error::<GraphicsError>();
}

#[test]
fn limits_defaults_match_documented_quotas() {
    let limits = Limits::default();
    assert_eq!(limits.max_image_bytes, 64 * 1024 * 1024);
    assert_eq!(limits.max_dimension, 8192);
    assert_eq!(limits.max_images, 256);
    assert_eq!(limits.max_placements, 1024);
    assert_eq!(limits.max_payload_bytes, 16 * 1024 * 1024);
    assert_eq!(limits, limits);
}

#[test]
fn rgba_image_accepts_exact_buffer() {
    let pixels = vec![0x10, 0x20, 0x30, 0xFF, 0x40, 0x50, 0x60, 0x80];
    let image = RgbaImage::new(2, 1, pixels.clone()).expect("valid pixels");
    assert_eq!(image.width, 2);
    assert_eq!(image.height, 1);
    assert_eq!(image.pixels, pixels);
    assert_eq!(image.clone(), image);
}

#[test]
fn rgba_image_rejects_bad_lengths_zero_dims_and_overflow() {
    assert!(RgbaImage::new(1, 1, Vec::new()).is_err());
    assert!(RgbaImage::new(1, 1, vec![0; 3]).is_err());
    assert!(RgbaImage::new(1, 1, vec![0; 5]).is_err());
    assert!(RgbaImage::new(0, 4, vec![0; 16]).is_err());
    assert!(RgbaImage::new(4, 0, vec![0; 16]).is_err());
    assert!(RgbaImage::new(0, 0, Vec::new()).is_err());
    assert!(RgbaImage::new(u32::MAX, u32::MAX, Vec::new()).is_err());
}

#[test]
fn base64_decodes_valid_vectors() {
    assert_eq!(decode_base64(b"", 0).expect("empty"), b"");
    assert_eq!(decode_base64(b"Zg==", 4).expect("f"), b"f");
    assert_eq!(decode_base64(b"Zm8=", 4).expect("fo"), b"fo");
    assert_eq!(decode_base64(b"Zm9v", 4).expect("foo"), b"foo");
    assert_eq!(decode_base64(b"Zm9vYmFy", 16).expect("foobar"), b"foobar");
    assert_eq!(
        decode_base64(b"AAECAwQFBgcICQoLDA0ODxAREhMUFRYXGBkaGxwdHh8=", 64).expect("binary"),
        (0u8..=0x1F).collect::<Vec<_>>()
    );
}

#[test]
fn base64_ignores_ascii_whitespace() {
    assert_eq!(
        decode_base64(b" \t\r\n Zm9v \nYmFy \t", 16).expect("spaced"),
        b"foobar"
    );
    assert_eq!(decode_base64(b"Z m 9 v", 4).expect("interspersed"), b"foo");
    assert_eq!(decode_base64(b"\n\r\t ", 0).expect("only whitespace"), b"");
}

#[test]
fn base64_rejects_non_alphabet_and_non_ascii() {
    for input in [
        &b"Zm9*"[..],
        &b"Zm9-"[..],
        &b"Zm9_"[..],
        &b"Zm9."[..],
        &b"Zm9\x00"[..],
        &[0x80, 0x81, 0x82, 0x83][..],
    ] {
        let error = decode_base64(input, 64).expect_err("invalid alphabet");
        assert!(!error.message().is_empty());
    }
}

#[test]
fn base64_validates_padding() {
    for input in [
        &b"Zg"[..],
        &b"Zg="[..],
        &b"Zg==="[..],
        &b"===="[..],
        &b"Z==="[..],
        &b"Zm=v"[..],
        &b"Zg==Zg=="[..],
        &b"=Zg="[..],
        &b"=Zm9v"[..],
    ] {
        assert!(
            decode_base64(input, 64).is_err(),
            "input {:?} should be rejected",
            input
        );
    }

    assert!(decode_base64(b"Zh==", 64).is_err());
    assert!(decode_base64(b"Zm9=", 64).is_err());
}

#[test]
fn base64_bounds_output_length() {
    assert!(decode_base64(b"Zm9v", 0).is_err());
    assert!(decode_base64(b"Zm9v", 2).is_err());
    assert_eq!(decode_base64(b"Zm9v", 3).expect("exact bound"), b"foo");
    assert!(decode_base64(b"Zm9vYmFy", 5).is_err());
    assert_eq!(
        decode_base64(b"Zm9vYmFy", 6).expect("exact bound"),
        b"foobar"
    );

    let mut padded = Vec::from(&b"Zm9v"[..]);
    padded.extend_from_slice(b" \n\t");
    assert!(decode_base64(&padded, 2).is_err());
}
