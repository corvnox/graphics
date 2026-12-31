// SPDX-License-Identifier: GPL-3.0-or-later

//! iTerm2 chunked transfer tests.

use super::png_samples::sample_png;
use super::protocol::{assert_sample_image, base64_encode, call, display_action};
use corvnox_graphics::{Iterm2Decoder, Limits};

#[test]
pub(super) fn chunked_filepart_fileend_displays_image() {
    let png = sample_png();
    let b64 = base64_encode(&png);
    let limits = Limits::default();
    let mut decoder = Iterm2Decoder::new();

    // Split at arbitrary (not quartet-aligned) offsets.
    let first = b64.len() / 3;
    let second = (b64.len() * 2) / 3;
    let part_one = format!(
        "FilePart=name=chunked.png;size={};width=4;height=3:{}",
        png.len(),
        &b64[..first]
    );
    let part_two = format!("FilePart=:{}", &b64[first..second]);
    let part_three = format!("FilePart=:{}", &b64[second..]);

    assert_eq!(
        call(&mut decoder, &part_one, &limits).expect("first part"),
        None
    );
    assert_eq!(
        call(&mut decoder, &part_two, &limits).expect("second part"),
        None
    );
    assert_eq!(
        call(&mut decoder, &part_three, &limits).expect("third part"),
        None
    );

    let (image, cols, rows) =
        display_action(call(&mut decoder, "FileEnd", &limits).expect("file end"));
    assert_sample_image(&image);
    assert_eq!(cols, Some(4));
    assert_eq!(rows, Some(3));

    // FileEnd may also carry the final base64 chunk.
    let split = b64.len() / 2;
    let first_payload = format!("FilePart=:{}", &b64[..split]);
    let end_payload = format!("FileEnd=:{}", &b64[split..]);
    assert_eq!(
        call(&mut decoder, &first_payload, &limits).expect("first part again"),
        None
    );
    let (image, cols, rows) =
        display_action(call(&mut decoder, &end_payload, &limits).expect("inline final chunk"));
    assert_sample_image(&image);
    assert_eq!(cols, None);
    assert_eq!(rows, None);
}

#[test]
pub(super) fn reset_drops_pending_transfer() {
    let b64 = base64_encode(&sample_png());
    let limits = Limits::default();
    let mut decoder = Iterm2Decoder::new();

    let part = format!("FilePart=:{}", &b64[..b64.len() / 2]);
    assert_eq!(call(&mut decoder, &part, &limits).expect("part"), None);
    decoder.reset();
    assert!(call(&mut decoder, "FileEnd", &limits).is_err());
}
