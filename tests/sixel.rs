// SPDX-License-Identifier: GPL-3.0-or-later

//! Public API tests for the bounded sixel decoder.

use corvnox_graphics::{Limits, RgbaImage, decode_sixel};

fn pixel(image: &RgbaImage, x: u32, y: u32) -> [u8; 4] {
    assert!(x < image.width && y < image.height, "pixel out of bounds");
    let offset = ((y * image.width + x) * 4) as usize;
    image.pixels[offset..offset + 4]
        .try_into()
        .expect("four channel pixel")
}

const RED: [u8; 4] = [255, 0, 0, 255];
const GREEN: [u8; 4] = [0, 255, 0, 255];
const BLUE: [u8; 4] = [0, 0, 255, 255];
const BLACK: [u8; 4] = [0, 0, 0, 255];
const TRANSPARENT: [u8; 4] = [0, 0, 0, 0];

#[test]
fn draws_basic_sixel_with_opaque_background() {
    let limits = Limits::default();
    let payload = b"\"1;1;2;2#1;2;100;0;0@@";
    let image = decode_sixel([0, 0, 0], payload, &limits).expect("basic image");

    assert_eq!(image.width, 2);
    assert_eq!(image.height, 2);
    assert_eq!(image.pixels.len(), 16);
    assert_eq!(pixel(&image, 0, 0), RED);
    assert_eq!(pixel(&image, 1, 0), RED);
    assert_eq!(pixel(&image, 0, 1), BLACK);
    assert_eq!(pixel(&image, 1, 1), BLACK);
}

#[test]
fn defines_selects_and_scales_color_registers() {
    let limits = Limits::default();
    let payload = b"\"1;1;4;1#1;2;100;0;0#2;2;0;100;0#3;2;0;50;100#1@#2@#3@#2@";
    let image = decode_sixel([0, 0, 0], payload, &limits).expect("colored image");

    assert_eq!(image.width, 4);
    assert_eq!(image.height, 1);
    assert_eq!(pixel(&image, 0, 0), RED);
    assert_eq!(pixel(&image, 1, 0), GREEN);
    assert_eq!(pixel(&image, 2, 0), [0, 128, 255, 255]);
    assert_eq!(pixel(&image, 3, 0), GREEN);
}

#[test]
fn repeats_glyphs_across_columns() {
    let limits = Limits::default();
    let payload = b"\"1;1;4;1#1;2;100;0;0!4@";
    let image = decode_sixel([0, 0, 0], payload, &limits).expect("repeated image");

    assert_eq!(image.width, 4);
    assert_eq!(image.height, 1);
    for x in 0..4 {
        assert_eq!(pixel(&image, x, 0), RED);
    }
}

#[test]
fn raster_attributes_set_canvas_and_clip_drawing() {
    let limits = Limits::default();

    let payload = b"\"1;1;5;12#1;2;100;0;0@";
    let image = decode_sixel([0, 0, 0], payload, &limits).expect("raster canvas");
    assert_eq!(image.width, 5);
    assert_eq!(image.height, 12);
    assert_eq!(pixel(&image, 0, 0), RED);
    assert_eq!(pixel(&image, 1, 0), BLACK);
    assert_eq!(pixel(&image, 0, 1), BLACK);
    assert_eq!(pixel(&image, 4, 11), BLACK);

    // Drawing beyond the declared raster is clipped to the raster size.
    let clipped =
        decode_sixel([0, 0, 0], b"\"1;1;2;2#1;2;100;0;0!10~", &limits).expect("clipped canvas");
    assert_eq!(clipped.width, 2);
    assert_eq!(clipped.height, 2);
    for y in 0..2 {
        for x in 0..2 {
            assert_eq!(pixel(&clipped, x, y), RED);
        }
    }
}

#[test]
fn carriage_return_rewinds_and_line_feed_advances_band() {
    let limits = Limits::default();

    let cr = decode_sixel([0, 0, 0], b"\"1;1;2;1#1;2;100;0;0@@$#2;2;0;100;0@", &limits)
        .expect("carriage return");
    assert_eq!(cr.width, 2);
    assert_eq!(cr.height, 1);
    assert_eq!(pixel(&cr, 0, 0), GREEN);
    assert_eq!(pixel(&cr, 1, 0), RED);

    let lf = decode_sixel([0, 0, 0], b"\"1;1;1;12#1;2;100;0;0~-#2;2;0;100;0@", &limits)
        .expect("line feed");
    assert_eq!(lf.width, 1);
    assert_eq!(lf.height, 12);
    for y in 0..6 {
        assert_eq!(pixel(&lf, 0, y), RED);
    }
    assert_eq!(pixel(&lf, 0, 6), GREEN);
    for y in 7..12 {
        assert_eq!(pixel(&lf, 0, y), BLACK);
    }
}

#[test]
fn p2_selects_transparent_or_register_zero_background() {
    let limits = Limits::default();
    let payload = b"\"1;1;2;2#0;2;0;0;100#1;2;100;0;0@";

    let transparent = decode_sixel([0, 1, 0], payload, &limits).expect("transparent sixel");
    assert_eq!(transparent.width, 2);
    assert_eq!(transparent.height, 2);
    assert_eq!(pixel(&transparent, 0, 0), RED);
    assert_eq!(pixel(&transparent, 1, 0), TRANSPARENT);
    assert_eq!(pixel(&transparent, 0, 1), TRANSPARENT);
    assert_eq!(pixel(&transparent, 1, 1), TRANSPARENT);

    for p2 in [0, 2] {
        let opaque = decode_sixel([0, p2, 0], payload, &limits).expect("opaque sixel");
        assert_eq!(pixel(&opaque, 0, 0), RED);
        assert_eq!(pixel(&opaque, 1, 0), BLUE);
        assert_eq!(pixel(&opaque, 0, 1), BLUE);
        assert_eq!(pixel(&opaque, 1, 1), BLUE);
    }
}

#[test]
fn rejects_oversized_dimensions_and_arithmetic_overflow() {
    let small = Limits {
        max_dimension: 4,
        ..Limits::default()
    };
    for payload in [
        &b"\"1;1;5;4"[..],
        &b"\"1;1;4;5"[..],
        &b"!5~"[..],
        &b"\"1;1;4294967295;1"[..],
        &b"\"1;1;1;99999999999999999999"[..],
    ] {
        let error = decode_sixel([0, 0, 0], payload, &small).expect_err("oversized sixel");
        assert!(!error.message().is_empty());
    }

    let banded = Limits {
        max_dimension: 12,
        ..Limits::default()
    };
    let error = decode_sixel([0, 0, 0], b"~-~-~", &banded).expect_err("third band too tall");
    assert!(!error.message().is_empty());

    let error =
        decode_sixel([0, 0, 0], b"!4294967295~", &Limits::default()).expect_err("huge repeat");
    assert!(!error.message().is_empty());
}

#[test]
fn rejects_oversized_image_bytes_before_allocation() {
    let limits = Limits {
        max_dimension: 64,
        max_image_bytes: 16,
        ..Limits::default()
    };
    let error =
        decode_sixel([0, 0, 0], b"\"1;1;4;4#1;2;100;0;0@", &limits).expect_err("too many bytes");
    assert!(error.message().contains("bytes"));

    let exact = Limits {
        max_dimension: 64,
        max_image_bytes: 64,
        ..Limits::default()
    };
    let image =
        decode_sixel([0, 0, 0], b"\"1;1;4;4#1;2;100;0;0@", &exact).expect("exact byte limit");
    assert_eq!(image.width, 4);
    assert_eq!(image.height, 4);
}

#[test]
fn rejects_payload_over_limit() {
    let limits = Limits {
        max_payload_bytes: 4,
        ..Limits::default()
    };
    let error = decode_sixel([0, 0, 0], b"\"1;1;1;1", &limits).expect_err("payload too large");
    assert!(error.message().contains("payload"));
}

#[test]
fn rejects_malformed_input() {
    let limits = Limits::default();
    let cases: &[&[u8]] = &[
        b"",
        b"$-",
        b"\"1;1;0;0",
        b"#",
        b"#1;2;100;0",
        b"#1;2;100;0;0;1",
        b"#1;2;101;0;0",
        b"#1;2;0;0;101",
        b"#1;1;0;0;0",
        b"#1;2",
        b"#1;2;",
        b"#1024;2;0;0;0",
        b"!~",
        b"!5",
        b"!5#1",
        b"!99999999999999999999~",
        b" ",
        b"\n",
        b"\x00",
        b"\x7f",
        b"\x80",
        b"\"",
        b"\"1;1;2",
        b"\"1;1;2;2;3",
        b"\"1;1;2;x",
        b"\"1;2;2;2;",
        b"#1;2;0;0;0\xff",
    ];

    for payload in cases {
        match decode_sixel([0, 0, 0], payload, &limits) {
            Ok(image) => panic!("payload {payload:?} should be rejected, got {image:?}"),
            Err(error) => assert!(!error.message().is_empty()),
        }
    }
}
