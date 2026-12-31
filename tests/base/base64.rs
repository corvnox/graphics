// SPDX-License-Identifier: GPL-3.0-or-later

//! Public Base64 decoder tests.

use corvnox_graphics::decode_base64;

#[test]
pub(super) fn base64_decodes_valid_vectors() {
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
pub(super) fn base64_ignores_ascii_whitespace() {
    assert_eq!(
        decode_base64(b" \t\r\n Zm9v \nYmFy \t", 16).expect("spaced"),
        b"foobar"
    );
    assert_eq!(decode_base64(b"Z m 9 v", 4).expect("interspersed"), b"foo");
    assert_eq!(decode_base64(b"\n\r\t ", 0).expect("only whitespace"), b"");
}

#[test]
pub(super) fn base64_rejects_non_alphabet_and_non_ascii() {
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
pub(super) fn base64_validates_padding() {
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
pub(super) fn base64_bounds_output_length() {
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
