// SPDX-License-Identifier: GPL-3.0-or-later

//! iTerm2 unsupported format tests.

use super::png_samples::sample_png;
use super::protocol::{base64_encode, call};
use corvnox_graphics::{Iterm2Decoder, Limits};

#[test]
pub(super) fn rejects_non_png_formats() {
    let limits = Limits::default();
    let mut decoder = Iterm2Decoder::new();

    let gif = base64_encode(b"GIF89a\x01\x00\x01\x00");
    let error = call(&mut decoder, &format!("File=:{gif}"), &limits).expect_err("gif");
    assert!(error.message().contains("PNG"));

    let jpeg = base64_encode(&[0xFF, 0xD8, 0xFF, 0xE0, 0x00, 0x10]);
    let error = call(&mut decoder, &format!("File=:{jpeg}"), &limits).expect_err("jpeg");
    assert!(error.message().contains("PNG"));

    let b64 = base64_encode(&sample_png());
    let error = call(&mut decoder, &format!("File=name=photo.jpg:{b64}"), &limits)
        .expect_err("non-png name");
    assert!(error.message().contains("PNG"));

    let error = call(
        &mut decoder,
        &format!("File=name=animation.gif:{b64}"),
        &limits,
    )
    .expect_err("non-png name with png payload");
    assert!(error.message().contains("PNG"));
}
