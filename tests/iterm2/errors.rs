// SPDX-License-Identifier: GPL-3.0-or-later

//! iTerm2 malformed payload tests.

use super::png_samples::sample_png;
use super::protocol::{base64_encode, call};
use corvnox_graphics::{Iterm2Action, Iterm2Decoder, Limits};

#[test]
pub(super) fn rejects_bad_payloads() {
    let b64 = base64_encode(&sample_png());
    let limits = Limits::default();
    let mut decoder = Iterm2Decoder::new();

    let cases = [
        "File=name=missing-colon.png".to_string(),
        "File=:not-valid-base64***".to_string(),
        format!("File=width=bogus:{b64}"),
        format!("File=height=-1:{b64}"),
        format!("File=inline=2:{b64}"),
        format!("File=preserveAspectRatio=maybe:{b64}"),
        format!("File=size=abc:{b64}"),
        format!("FilePart=missing-equals:{b64}"),
        "FileEnd".to_string(),
        "FileEnd=".to_string(),
        format!("FileEnd=:{}", &b64[..4]),
    ];

    for payload in cases {
        decoder.reset();
        let error = call(&mut decoder, &payload, &limits)
            .expect_err(&format!("payload {payload:?} should be rejected"));
        assert!(!error.message().is_empty());
    }

    // An unrecognized OSC 1337 command is ignored rather than failing.
    assert_eq!(
        call(&mut decoder, "CurrentDir=/tmp", &limits).expect("unrelated command"),
        Some(Iterm2Action::Ignore)
    );
}
