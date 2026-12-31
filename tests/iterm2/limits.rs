// SPDX-License-Identifier: GPL-3.0-or-later

//! iTerm2 payload limit tests.

use super::png_samples::sample_png;
use super::protocol::{assert_sample_image, base64_encode, call, display_action};
use corvnox_graphics::{Iterm2Decoder, Limits};

#[test]
pub(super) fn enforces_payload_limit() {
    let png = sample_png();
    let b64 = base64_encode(&png);
    assert!(b64.len() > 8);

    let small = Limits {
        max_payload_bytes: 8,
        ..Limits::default()
    };
    let mut decoder = Iterm2Decoder::new();
    let error =
        call(&mut decoder, &format!("File=:{b64}"), &small).expect_err("single payload too large");
    assert!(error.message().contains("payload"));

    // Chunk accumulation is bounded before appending past the limit.
    let limits = Limits {
        max_payload_bytes: b64.len() - 1,
        ..Limits::default()
    };
    let split = b64.len() / 2;
    let part_one = format!("FilePart=:{}", &b64[..split]);
    let part_two = format!("FilePart=:{}", &b64[split..]);
    assert_eq!(
        call(&mut decoder, &part_one, &limits).expect("first half"),
        None
    );
    let error = call(&mut decoder, &part_two, &limits).expect_err("accumulation too large");
    assert!(error.message().contains("payload"));
    // Failed accumulation clears pending state.
    assert!(call(&mut decoder, "FileEnd", &limits).is_err());

    // The declared size is also checked against the limit.
    let mut decoder = Iterm2Decoder::new();
    let error = call(
        &mut decoder,
        &format!("File=size={}:{b64}", png.len() + 100),
        &limits,
    )
    .expect_err("declared size too large");
    assert!(error.message().contains("payload"));

    // Exactly the encoded payload length is accepted.
    let exact = Limits {
        max_payload_bytes: b64.len(),
        ..Limits::default()
    };
    let mut decoder = Iterm2Decoder::new();
    let (image, _, _) = display_action(
        call(&mut decoder, &format!("File=:{b64}"), &exact).expect("exact payload limit"),
    );
    assert_sample_image(&image);
}
