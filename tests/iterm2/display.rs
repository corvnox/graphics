// SPDX-License-Identifier: GPL-3.0-or-later

//! iTerm2 image display and dimension tests.

use super::png_samples::sample_png;
use super::protocol::{assert_sample_image, base64_encode, call, display_action};
use corvnox_graphics::{Iterm2Action, Iterm2Decoder, Limits};

#[test]
pub(super) fn displays_png_with_cell_dimensions() {
    let b64 = base64_encode(&sample_png());
    let limits = Limits::default();
    let mut decoder = Iterm2Decoder::new();

    let payload = format!("File=width=10;height=5:{b64}");
    let (image, cols, rows) = display_action(call(&mut decoder, &payload, &limits).expect("valid"));
    assert_sample_image(&image);
    assert_eq!(cols, Some(10));
    assert_eq!(rows, Some(5));
}

#[test]
pub(super) fn displays_png_with_pixel_and_auto_dimensions() {
    let png = sample_png();
    let b64 = base64_encode(&png);
    let limits = Limits::default();
    let mut decoder = Iterm2Decoder::new();

    // 20px / 8 = 3 cells (rounded up), 32px / 16 = 2 rows.
    let payload = format!(
        "File=name=pic.png;size={};width=20px;height=32px;preserveAspectRatio=1:{b64}",
        png.len()
    );
    let (image, cols, rows) = display_action(call(&mut decoder, &payload, &limits).expect("px"));
    assert_sample_image(&image);
    assert_eq!(cols, Some(3));
    assert_eq!(rows, Some(2));

    let payload = format!("File=width=auto;height=50%:{b64}");
    let (image, cols, rows) =
        display_action(call(&mut decoder, &payload, &limits).expect("auto/percent"));
    assert_sample_image(&image);
    assert_eq!(cols, None);
    assert_eq!(rows, None);
}

#[test]
pub(super) fn inline_zero_returns_ignore() {
    let b64 = base64_encode(&sample_png());
    let limits = Limits::default();
    let mut decoder = Iterm2Decoder::new();

    let payload = format!("File=inline=0:{b64}");
    assert_eq!(
        call(&mut decoder, &payload, &limits).expect("inline=0"),
        Some(Iterm2Action::Ignore)
    );

    // A download-only transfer is ignored even if its payload is not an image.
    let non_png = base64_encode(b"plain text");
    let payload = format!("File=name=notes.txt;inline=0:{non_png}");
    assert_eq!(
        call(&mut decoder, &payload, &limits).expect("inline=0 non-png"),
        Some(Iterm2Action::Ignore)
    );

    let payload = format!("FilePart=inline=0:{b64}");
    assert_eq!(
        call(&mut decoder, &payload, &limits).expect("chunk inline=0 part"),
        None
    );
    assert_eq!(
        call(&mut decoder, "FileEnd", &limits).expect("chunk inline=0 end"),
        Some(Iterm2Action::Ignore)
    );
}
