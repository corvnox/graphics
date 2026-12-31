// SPDX-License-Identifier: GPL-3.0-or-later

//! Unit tests for the Base64 decoder.

use super::decode_base64;

#[test]
fn decodes_rfc_examples() {
    assert_eq!(decode_base64(b"", 16).expect("empty"), b"");
    assert_eq!(decode_base64(b"Zg==", 16).expect("f"), b"f");
    assert_eq!(decode_base64(b"Zm8=", 16).expect("fo"), b"fo");
    assert_eq!(decode_base64(b"Zm9v", 16).expect("foo"), b"foo");
    assert_eq!(decode_base64(b"Zm9vYmFy", 16).expect("foobar"), b"foobar");
}

#[test]
fn ignores_ascii_whitespace() {
    assert_eq!(
        decode_base64(b" Zm9v\r\nYmFy\t", 16).expect("whitespace"),
        b"foobar"
    );
    assert_eq!(decode_base64(b" \n\t\r\x0c", 0).expect("blank"), b"");
}

#[test]
fn rejects_invalid_alphabet() {
    assert!(decode_base64(b"Zm9*", 16).is_err());
    assert!(decode_base64(b"Zm9_", 16).is_err());
    assert!(decode_base64(b"Zm9-", 16).is_err());
    assert!(decode_base64(&[0x80, 0x81, 0x82, 0x83], 16).is_err());
}

#[test]
fn rejects_malformed_padding() {
    assert!(decode_base64(b"Zg", 16).is_err());
    assert!(decode_base64(b"Zg=", 16).is_err());
    assert!(decode_base64(b"Zg===", 16).is_err());
    assert!(decode_base64(b"====", 16).is_err());
    assert!(decode_base64(b"Z===", 16).is_err());
    assert!(decode_base64(b"Zm=v", 16).is_err());
    assert!(decode_base64(b"Zg==Zg==", 16).is_err());
}

#[test]
fn rejects_nonzero_trailing_bits() {
    assert!(decode_base64(b"Zh==", 16).is_err());
    assert!(decode_base64(b"Zm9=", 16).is_err());
}

#[test]
fn enforces_output_limit_before_decoding() {
    assert!(decode_base64(b"Zm9v", 2).is_err());
    assert_eq!(decode_base64(b"Zm9v", 3).expect("exact cap"), b"foo");
    assert!(decode_base64(b"Zg==", 0).is_err());
}
