// SPDX-License-Identifier: GPL-3.0-or-later

//! Public API tests for the iTerm2 inline image decoder.

use corvnox_graphics::{GraphicsError, Iterm2Action, Iterm2Decoder, Limits, RgbaImage};

const SIGNATURE: [u8; 8] = [0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A];
const CELL_WIDTH: u32 = 8;
const CELL_HEIGHT: u32 = 16;

fn crc32(bytes: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFFu32;
    for &byte in bytes {
        crc ^= u32::from(byte);
        for _ in 0..8 {
            if crc & 1 != 0 {
                crc = 0xEDB8_8320 ^ (crc >> 1);
            } else {
                crc >>= 1;
            }
        }
    }
    crc ^ 0xFFFF_FFFF
}

fn adler32(bytes: &[u8]) -> u32 {
    let mut low = 1u32;
    let mut high = 0u32;
    for &byte in bytes {
        low = (low + u32::from(byte)) % 65_521;
        high = (high + low) % 65_521;
    }
    (high << 16) | low
}

fn stored_zlib(data: &[u8]) -> Vec<u8> {
    let mut out = vec![0x78, 0x01, 0x01];
    let length = u16::try_from(data.len()).expect("stored block length");
    out.extend_from_slice(&length.to_le_bytes());
    out.extend_from_slice(&(!length).to_le_bytes());
    out.extend_from_slice(data);
    out.extend_from_slice(&adler32(data).to_be_bytes());
    out
}

fn chunk(kind: &[u8; 4], data: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(12 + data.len());
    out.extend_from_slice(
        &u32::try_from(data.len())
            .expect("chunk length")
            .to_be_bytes(),
    );
    out.extend_from_slice(kind);
    out.extend_from_slice(data);
    let checksum = crc32(&out[4..]);
    out.extend_from_slice(&checksum.to_be_bytes());
    out
}

/// Builds a 2x2 RGBA PNG:
/// row 0: red, green; row 1: blue, white.
fn sample_png() -> Vec<u8> {
    let raw = [
        0, 255, 0, 0, 255, 0, 255, 0, 255, // filter + red, green
        0, 0, 0, 255, 255, 255, 255, 255, 255, // filter + blue, white
    ];
    let mut ihdr = Vec::with_capacity(13);
    ihdr.extend_from_slice(&2u32.to_be_bytes());
    ihdr.extend_from_slice(&2u32.to_be_bytes());
    ihdr.push(8); // bit depth
    ihdr.push(6); // RGBA
    ihdr.push(0); // compression
    ihdr.push(0); // filter method
    ihdr.push(0); // interlace

    let mut png = SIGNATURE.to_vec();
    png.extend_from_slice(&chunk(b"IHDR", &ihdr));
    png.extend_from_slice(&chunk(b"IDAT", &stored_zlib(&raw)));
    png.extend_from_slice(&chunk(b"IEND", &[]));
    png
}

fn base64_encode(data: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::new();
    for group in data.chunks(3) {
        let first = group[0];
        let second = group.get(1).copied().unwrap_or(0);
        let third = group.get(2).copied().unwrap_or(0);
        out.push(ALPHABET[(first >> 2) as usize] as char);
        out.push(ALPHABET[(((first & 0x03) << 4) | (second >> 4)) as usize] as char);
        if group.len() > 1 {
            out.push(ALPHABET[(((second & 0x0F) << 2) | (third >> 6)) as usize] as char);
        } else {
            out.push('=');
        }
        if group.len() > 2 {
            out.push(ALPHABET[(third & 0x3F) as usize] as char);
        } else {
            out.push('=');
        }
    }
    out
}

fn pixel(image: &RgbaImage, x: u32, y: u32) -> [u8; 4] {
    assert!(x < image.width && y < image.height, "pixel out of bounds");
    let offset = ((y * image.width + x) * 4) as usize;
    image.pixels[offset..offset + 4]
        .try_into()
        .expect("four channel pixel")
}

fn assert_sample_image(image: &RgbaImage) {
    assert_eq!((image.width, image.height), (2, 2));
    assert_eq!(pixel(image, 0, 0), [255, 0, 0, 255]);
    assert_eq!(pixel(image, 1, 0), [0, 255, 0, 255]);
    assert_eq!(pixel(image, 0, 1), [0, 0, 255, 255]);
    assert_eq!(pixel(image, 1, 1), [255, 255, 255, 255]);
}

fn display_action(result: Option<Iterm2Action>) -> (RgbaImage, Option<u32>, Option<u32>) {
    match result {
        Some(Iterm2Action::Display { image, cols, rows }) => (image, cols, rows),
        other => panic!("expected Display, got {other:?}"),
    }
}

fn call(
    decoder: &mut Iterm2Decoder,
    payload: &str,
    limits: &Limits,
) -> Result<Option<Iterm2Action>, GraphicsError> {
    decoder.handle(payload.as_bytes(), limits, CELL_WIDTH, CELL_HEIGHT)
}

#[test]
fn displays_png_with_cell_dimensions() {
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
fn displays_png_with_pixel_and_auto_dimensions() {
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
fn inline_zero_returns_ignore() {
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

#[test]
fn chunked_filepart_fileend_displays_image() {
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
fn reset_drops_pending_transfer() {
    let b64 = base64_encode(&sample_png());
    let limits = Limits::default();
    let mut decoder = Iterm2Decoder::new();

    let part = format!("FilePart=:{}", &b64[..b64.len() / 2]);
    assert_eq!(call(&mut decoder, &part, &limits).expect("part"), None);
    decoder.reset();
    assert!(call(&mut decoder, "FileEnd", &limits).is_err());
}

#[test]
fn rejects_bad_payloads() {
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

#[test]
fn enforces_payload_limit() {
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

#[test]
fn rejects_non_png_formats() {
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
