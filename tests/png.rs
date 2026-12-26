// SPDX-License-Identifier: GPL-3.0-or-later

//! Public API tests for the bounded PNG decoder.
//!
//! Images are built in memory from raw chunks with a minimal stored-DEFLATE
//! zlib encoder, real CRC-32 chunk checksums and forward scanline filters.

use corvnox_graphics::{Limits, RgbaImage, decode_png};

const SIGNATURE: [u8; 8] = [0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A];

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

/// Encodes `data` as a zlib stream of stored DEFLATE blocks.
fn stored_zlib(data: &[u8]) -> Vec<u8> {
    let mut out = vec![0x78, 0x01];
    if data.is_empty() {
        out.extend_from_slice(&[0x01, 0x00, 0x00, 0xFF, 0xFF]);
    } else {
        let mut offset = 0usize;
        while offset < data.len() {
            let take = (data.len() - offset).min(65_535);
            let final_block = offset + take == data.len();
            out.push(if final_block { 0x01 } else { 0x00 });
            let length = u16::try_from(take).expect("stored block length");
            out.extend_from_slice(&length.to_le_bytes());
            out.extend_from_slice(&(!length).to_le_bytes());
            out.extend_from_slice(&data[offset..offset + take]);
            offset += take;
        }
    }
    out.extend_from_slice(&adler32(data).to_be_bytes());
    out
}

/// Builds a PNG chunk with a valid CRC-32 checksum over type and data.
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

fn ihdr_data_with(
    width: u32,
    height: u32,
    bit_depth: u8,
    color_type: u8,
    compression: u8,
    filter_method: u8,
    interlace: u8,
) -> Vec<u8> {
    let mut data = Vec::with_capacity(13);
    data.extend_from_slice(&width.to_be_bytes());
    data.extend_from_slice(&height.to_be_bytes());
    data.push(bit_depth);
    data.push(color_type);
    data.push(compression);
    data.push(filter_method);
    data.push(interlace);
    data
}

fn ihdr_data(width: u32, height: u32, bit_depth: u8, color_type: u8) -> Vec<u8> {
    ihdr_data_with(width, height, bit_depth, color_type, 0, 0, 0)
}

fn paeth(left: u8, up: u8, upper_left: u8) -> u8 {
    let prediction = i32::from(left) + i32::from(up) - i32::from(upper_left);
    let left_distance = (prediction - i32::from(left)).abs();
    let up_distance = (prediction - i32::from(up)).abs();
    let diagonal_distance = (prediction - i32::from(upper_left)).abs();
    if left_distance <= up_distance && left_distance <= diagonal_distance {
        left
    } else if up_distance <= diagonal_distance {
        up
    } else {
        upper_left
    }
}

/// Applies the selected per-row PNG filters to raw scanline bytes.
fn filtered_scanlines(rows: &[Vec<u8>], bpp: usize, filters: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    for (y, row) in rows.iter().enumerate() {
        let filter = filters.get(y).copied().unwrap_or(0);
        out.push(filter);
        for (index, &value) in row.iter().enumerate() {
            let left = if index >= bpp { row[index - bpp] } else { 0 };
            let up = if y > 0 { rows[y - 1][index] } else { 0 };
            let upper_left = if y > 0 && index >= bpp {
                rows[y - 1][index - bpp]
            } else {
                0
            };
            let predictor = match filter {
                0 => 0,
                1 => left,
                2 => up,
                3 => ((u16::from(left) + u16::from(up)) / 2) as u8,
                4 => paeth(left, up, upper_left),
                _ => panic!("unsupported test filter {filter}"),
            };
            out.push(value.wrapping_sub(predictor));
        }
    }
    out
}

fn png_from_chunks(chunks: &[Vec<u8>]) -> Vec<u8> {
    let mut out = SIGNATURE.to_vec();
    for chunk in chunks {
        out.extend_from_slice(chunk);
    }
    out
}

struct PngSpec<'a> {
    width: u32,
    height: u32,
    bit_depth: u8,
    color_type: u8,
    palette: Option<&'a [u8]>,
    trns: Option<&'a [u8]>,
    scanlines: &'a [u8],
}

impl PngSpec<'_> {
    fn build(&self) -> Vec<u8> {
        let mut chunks = vec![chunk(
            b"IHDR",
            &ihdr_data(self.width, self.height, self.bit_depth, self.color_type),
        )];
        if let Some(palette) = self.palette {
            chunks.push(chunk(b"PLTE", palette));
        }
        if let Some(trns) = self.trns {
            chunks.push(chunk(b"tRNS", trns));
        }
        chunks.push(chunk(b"IDAT", &stored_zlib(self.scanlines)));
        chunks.push(chunk(b"IEND", &[]));
        png_from_chunks(&chunks)
    }
}

/// Builds an unfiltered PNG from raw row bytes.
fn plain_png(
    width: u32,
    height: u32,
    bit_depth: u8,
    color_type: u8,
    palette: Option<&[u8]>,
    trns: Option<&[u8]>,
    rows: &[Vec<u8>],
) -> Vec<u8> {
    assert_eq!(
        usize::try_from(height).expect("height fits usize"),
        rows.len()
    );
    let bpp = rows[0].len() / usize::try_from(width).expect("width fits usize");
    let scanlines = filtered_scanlines(rows, bpp, &[]);
    PngSpec {
        width,
        height,
        bit_depth,
        color_type,
        palette,
        trns,
        scanlines: &scanlines,
    }
    .build()
}

fn minimal_png(width: u32, height: u32, depth: u8, color_type: u8) -> Vec<u8> {
    png_from_chunks(&[
        chunk(b"IHDR", &ihdr_data(width, height, depth, color_type)),
        chunk(b"IDAT", &stored_zlib(&[])),
        chunk(b"IEND", &[]),
    ])
}

fn pixel(image: &RgbaImage, x: u32, y: u32) -> [u8; 4] {
    assert!(x < image.width && y < image.height, "pixel out of bounds");
    let offset = ((y * image.width + x) * 4) as usize;
    image.pixels[offset..offset + 4]
        .try_into()
        .expect("four channel pixel")
}

fn chunk_offset(png: &[u8], kind: &[u8; 4]) -> usize {
    let mut pos = SIGNATURE.len();
    loop {
        let length = usize::try_from(u32::from_be_bytes(
            png[pos..pos + 4].try_into().expect("chunk length"),
        ))
        .expect("chunk length fits usize");
        if png[pos + 4..pos + 8] == kind[..] {
            return pos;
        }
        pos += 12 + length;
    }
}

#[test]
fn decodes_grayscale_8_bit_with_trns() {
    let rows = vec![vec![10, 127, 255]];
    let png = plain_png(3, 1, 8, 0, None, Some(&[0x00, 0x7F]), &rows);
    let image = decode_png(&png, &Limits::default()).expect("grayscale image");

    assert_eq!((image.width, image.height), (3, 1));
    assert_eq!(image.pixels.len(), 12);
    assert_eq!(pixel(&image, 0, 0), [10, 10, 10, 255]);
    assert_eq!(pixel(&image, 1, 0), [127, 127, 127, 0]);
    assert_eq!(pixel(&image, 2, 0), [255, 255, 255, 255]);
}

#[test]
fn decodes_rgb_8_bit_with_trns() {
    let rows = vec![vec![1, 2, 3, 4, 5, 6], vec![255, 0, 0, 0, 255, 0]];
    let trns = [0x00, 0x01, 0x00, 0x02, 0x00, 0x03];
    let png = plain_png(2, 2, 8, 2, None, Some(&trns), &rows);
    let image = decode_png(&png, &Limits::default()).expect("rgb image");

    assert_eq!((image.width, image.height), (2, 2));
    assert_eq!(pixel(&image, 0, 0), [1, 2, 3, 0]);
    assert_eq!(pixel(&image, 1, 0), [4, 5, 6, 255]);
    assert_eq!(pixel(&image, 0, 1), [255, 0, 0, 255]);
    assert_eq!(pixel(&image, 1, 1), [0, 255, 0, 255]);
}

#[test]
fn decodes_palette_with_trns_and_ignores_ancillary_chunks() {
    let palette = [255, 0, 0, 0, 255, 0, 0, 0, 255];
    let trns = [128, 0];
    let rows = vec![vec![0, 1], vec![2, 0]];
    let scanlines = filtered_scanlines(&rows, 1, &[]);
    let png = png_from_chunks(&[
        chunk(b"IHDR", &ihdr_data(2, 2, 8, 3)),
        chunk(b"tEXt", b"comment\0ignored before image data"),
        chunk(b"PLTE", &palette),
        chunk(b"tRNS", &trns),
        chunk(b"IDAT", &stored_zlib(&scanlines)),
        chunk(b"tEXt", b"comment\0ignored after image data"),
        chunk(b"IEND", &[]),
    ]);
    let image = decode_png(&png, &Limits::default()).expect("palette image");

    assert_eq!((image.width, image.height), (2, 2));
    assert_eq!(pixel(&image, 0, 0), [255, 0, 0, 128]);
    assert_eq!(pixel(&image, 1, 0), [0, 255, 0, 0]);
    assert_eq!(pixel(&image, 0, 1), [0, 0, 255, 255]);
    assert_eq!(pixel(&image, 1, 1), [255, 0, 0, 128]);
}

#[test]
fn decodes_gray_alpha_8_bit() {
    let rows = vec![vec![10, 255, 200, 0]];
    let png = plain_png(2, 1, 8, 4, None, None, &rows);
    let image = decode_png(&png, &Limits::default()).expect("gray alpha image");

    assert_eq!((image.width, image.height), (2, 1));
    assert_eq!(pixel(&image, 0, 0), [10, 10, 10, 255]);
    assert_eq!(pixel(&image, 1, 0), [200, 200, 200, 0]);
}

#[test]
fn decodes_rgba_8_bit() {
    let rows = vec![vec![1, 2, 3, 4, 5, 6, 7, 8]];
    let png = plain_png(2, 1, 8, 6, None, None, &rows);
    let image = decode_png(&png, &Limits::default()).expect("rgba image");

    assert_eq!((image.width, image.height), (2, 1));
    assert_eq!(pixel(&image, 0, 0), [1, 2, 3, 4]);
    assert_eq!(pixel(&image, 1, 0), [5, 6, 7, 8]);
}

#[test]
fn decodes_16_bit_color_types() {
    let rgba = vec![vec![
        0x12, 0x34, 0x56, 0x78, 0x9A, 0xBC, 0xDE, 0xF0, 0xFF, 0xFF, 0x80, 0x00, 0x7F, 0xFF, 0x00,
        0x01,
    ]];
    let png = plain_png(2, 1, 16, 6, None, None, &rgba);
    let image = decode_png(&png, &Limits::default()).expect("rgba16 image");
    assert_eq!(pixel(&image, 0, 0), [0x12, 0x56, 0x9A, 0xDE]);
    assert_eq!(pixel(&image, 1, 0), [0xFF, 0x80, 0x7F, 0x00]);

    // Exact 16-bit tRNS comparison must distinguish the low byte.
    let gray = vec![vec![0x12, 0x34, 0x12, 0x35]];
    let png = plain_png(2, 1, 16, 0, None, Some(&[0x12, 0x34]), &gray);
    let image = decode_png(&png, &Limits::default()).expect("gray16 trns image");
    assert_eq!(pixel(&image, 0, 0), [0x12, 0x12, 0x12, 0]);
    assert_eq!(pixel(&image, 1, 0), [0x12, 0x12, 0x12, 255]);

    let rgb = vec![vec![0x12, 0x34, 0x56, 0x78, 0x9A, 0xBC]];
    let trns = [0x12, 0x34, 0x56, 0x78, 0x9A, 0xBC];
    let png = plain_png(1, 1, 16, 2, None, Some(&trns), &rgb);
    let image = decode_png(&png, &Limits::default()).expect("rgb16 trns image");
    assert_eq!(pixel(&image, 0, 0), [0x12, 0x56, 0x9A, 0]);

    let gray_alpha = vec![vec![0x12, 0x34, 0xAB, 0xCD]];
    let png = plain_png(1, 1, 16, 4, None, None, &gray_alpha);
    let image = decode_png(&png, &Limits::default()).expect("gray alpha16 image");
    assert_eq!(pixel(&image, 0, 0), [0x12, 0x12, 0x12, 0xAB]);
}

#[test]
fn applies_all_scanline_filters() {
    let rows: Vec<Vec<u8>> = (0u8..5)
        .map(|row| {
            (0u8..3)
                .flat_map(|column| {
                    let base = row.wrapping_mul(37).wrapping_add(column.wrapping_mul(53));
                    [
                        base,
                        base.wrapping_add(11),
                        base.wrapping_add(23),
                        base.wrapping_add(41),
                    ]
                })
                .collect()
        })
        .collect();
    let scanlines = filtered_scanlines(&rows, 4, &[0, 1, 2, 3, 4]);
    let png = PngSpec {
        width: 3,
        height: 5,
        bit_depth: 8,
        color_type: 6,
        palette: None,
        trns: None,
        scanlines: &scanlines,
    }
    .build();
    let image = decode_png(&png, &Limits::default()).expect("filtered image");

    assert_eq!((image.width, image.height), (3, 5));
    for (y, row) in rows.iter().enumerate() {
        for (x, expected) in row.as_chunks::<4>().0.iter().enumerate() {
            let actual = pixel(&image, x as u32, y as u32);
            assert_eq!(actual, *expected, "pixel ({x},{y})");
        }
    }
}

#[test]
fn applies_filters_with_16_bit_pixel_stride() {
    let rows = vec![
        (0u8..24).collect::<Vec<_>>(),
        (0u8..24)
            .map(|value| value.wrapping_mul(7).wrapping_add(3))
            .collect::<Vec<_>>(),
    ];
    let scanlines = filtered_scanlines(&rows, 8, &[1, 4]);
    let png = PngSpec {
        width: 3,
        height: 2,
        bit_depth: 16,
        color_type: 6,
        palette: None,
        trns: None,
        scanlines: &scanlines,
    }
    .build();
    let image = decode_png(&png, &Limits::default()).expect("16-bit filtered image");

    assert_eq!((image.width, image.height), (3, 2));
    for (y, row) in rows.iter().enumerate() {
        for x in 0..3usize {
            let base = x * 8;
            let expected = [row[base], row[base + 2], row[base + 4], row[base + 6]];
            assert_eq!(pixel(&image, x as u32, y as u32), expected);
        }
    }
}

#[test]
fn concatenates_multiple_idat_chunks() {
    let rows = vec![
        vec![1, 2, 3, 4, 5, 6, 7, 8],
        vec![9, 10, 11, 12, 13, 14, 15, 16],
    ];
    let scanlines = filtered_scanlines(&rows, 4, &[0, 3]);
    let zlib = stored_zlib(&scanlines);
    let midpoint = zlib.len() / 2;
    let png = png_from_chunks(&[
        chunk(b"IHDR", &ihdr_data(2, 2, 8, 6)),
        chunk(b"IDAT", &zlib[..midpoint]),
        chunk(b"IDAT", &[]),
        chunk(b"IDAT", &zlib[midpoint..]),
        chunk(b"IEND", &[]),
    ]);
    let image = decode_png(&png, &Limits::default()).expect("multiple idat image");

    assert_eq!((image.width, image.height), (2, 2));
    for (y, row) in rows.iter().enumerate() {
        for (x, expected) in row.as_chunks::<4>().0.iter().enumerate() {
            let actual = pixel(&image, x as u32, y as u32);
            assert_eq!(actual, *expected, "pixel ({x},{y})");
        }
    }
}

#[test]
fn rejects_bad_chunk_crc() {
    let rows = vec![vec![1, 2, 3, 4]];
    let png = plain_png(1, 1, 8, 6, None, None, &rows);
    assert!(decode_png(&png, &Limits::default()).is_ok());

    for kind in [b"IHDR", b"IDAT", b"IEND"] {
        let mut corrupt = png.clone();
        let offset = chunk_offset(&corrupt, kind);
        let length = usize::try_from(u32::from_be_bytes(
            corrupt[offset..offset + 4]
                .try_into()
                .expect("chunk length"),
        ))
        .expect("chunk length fits usize");
        corrupt[offset + 8 + length] ^= 0x01;
        let error = decode_png(&corrupt, &Limits::default()).expect_err("bad crc");
        assert!(
            error.message().contains("CRC"),
            "unexpected message: {}",
            error.message()
        );
    }
}

#[test]
fn rejects_oversized_dimensions_and_quotas() {
    let rows = vec![vec![0u8; 16]; 4];
    let png = plain_png(4, 4, 8, 6, None, None, &rows);

    let dimension_limited = Limits {
        max_dimension: 3,
        ..Limits::default()
    };
    let error = decode_png(&png, &dimension_limited).expect_err("dimension limit");
    assert!(
        error.message().contains("dimension"),
        "unexpected message: {}",
        error.message()
    );
    let exact_dimension = Limits {
        max_dimension: 4,
        ..Limits::default()
    };
    assert!(decode_png(&png, &exact_dimension).is_ok());

    let byte_limited = Limits {
        max_image_bytes: 63,
        ..Limits::default()
    };
    let error = decode_png(&png, &byte_limited).expect_err("byte quota");
    assert!(
        error.message().contains("bytes"),
        "unexpected message: {}",
        error.message()
    );
    let exact_bytes = Limits {
        max_image_bytes: 64,
        ..Limits::default()
    };
    let image = decode_png(&png, &exact_bytes).expect("exact byte limit");
    assert_eq!(image.pixels.len(), 64);

    let payload_limited = Limits {
        max_payload_bytes: png.len() - 1,
        ..Limits::default()
    };
    let error = decode_png(&png, &payload_limited).expect_err("payload limit");
    assert!(
        error.message().contains("payload"),
        "unexpected message: {}",
        error.message()
    );
    let exact_payload = Limits {
        max_payload_bytes: png.len(),
        ..Limits::default()
    };
    assert!(decode_png(&png, &exact_payload).is_ok());
}

#[test]
fn rejects_invalid_headers_and_unknown_critical_chunks() {
    let limits = Limits::default();

    for (depth, color_type) in [
        (4u8, 0u8),
        (8, 1),
        (8, 5),
        (8, 7),
        (16, 3),
        (1, 0),
        (8, 9),
        (16, 9),
    ] {
        let png = minimal_png(1, 1, depth, color_type);
        assert!(
            decode_png(&png, &limits).is_err(),
            "depth {depth} color type {color_type} must fail"
        );
    }

    assert!(decode_png(&minimal_png(0, 1, 8, 6), &limits).is_err());
    assert!(decode_png(&minimal_png(1, 0, 8, 6), &limits).is_err());
    assert!(decode_png(&minimal_png(u32::MAX, u32::MAX, 8, 6), &limits).is_err());

    let too_big = minimal_png(8192, 8192, 8, 6);
    let error = decode_png(&too_big, &limits).expect_err("byte quota");
    assert!(error.message().contains("bytes"));

    let compression = png_from_chunks(&[
        chunk(b"IHDR", &ihdr_data_with(1, 1, 8, 6, 1, 0, 0)),
        chunk(b"IDAT", &stored_zlib(&[])),
        chunk(b"IEND", &[]),
    ]);
    assert!(decode_png(&compression, &limits).is_err());

    let filter_method = png_from_chunks(&[
        chunk(b"IHDR", &ihdr_data_with(1, 1, 8, 6, 0, 1, 0)),
        chunk(b"IDAT", &stored_zlib(&[])),
        chunk(b"IEND", &[]),
    ]);
    assert!(decode_png(&filter_method, &limits).is_err());

    let interlaced = png_from_chunks(&[
        chunk(b"IHDR", &ihdr_data_with(1, 1, 8, 6, 0, 0, 1)),
        chunk(b"IDAT", &stored_zlib(&[])),
        chunk(b"IEND", &[]),
    ]);
    let error = decode_png(&interlaced, &limits).expect_err("interlaced");
    assert!(
        error.message().contains("interlacing"),
        "unexpected message: {}",
        error.message()
    );

    let rows = vec![vec![1, 2, 3, 4]];
    let scanlines = filtered_scanlines(&rows, 4, &[]);
    let unknown_critical = png_from_chunks(&[
        chunk(b"IHDR", &ihdr_data(1, 1, 8, 6)),
        chunk(b"ABCD", &[1, 2, 3]),
        chunk(b"IDAT", &stored_zlib(&scanlines)),
        chunk(b"IEND", &[]),
    ]);
    let error = decode_png(&unknown_critical, &limits).expect_err("unknown critical");
    assert!(
        error.message().contains("critical"),
        "unexpected message: {}",
        error.message()
    );

    let invalid_type = png_from_chunks(&[
        chunk(b"IHDR", &ihdr_data(1, 1, 8, 6)),
        chunk(b"Ab1D", &[]),
        chunk(b"IDAT", &stored_zlib(&scanlines)),
        chunk(b"IEND", &[]),
    ]);
    assert!(decode_png(&invalid_type, &limits).is_err());

    let ancillary_first = png_from_chunks(&[
        chunk(b"tEXt", b"key\0value"),
        chunk(b"IHDR", &ihdr_data(1, 1, 8, 6)),
        chunk(b"IDAT", &stored_zlib(&scanlines)),
        chunk(b"IEND", &[]),
    ]);
    assert!(decode_png(&ancillary_first, &limits).is_err());

    let duplicate_ihdr = png_from_chunks(&[
        chunk(b"IHDR", &ihdr_data(1, 1, 8, 6)),
        chunk(b"IHDR", &ihdr_data(1, 1, 8, 6)),
        chunk(b"IDAT", &stored_zlib(&scanlines)),
        chunk(b"IEND", &[]),
    ]);
    assert!(decode_png(&duplicate_ihdr, &limits).is_err());
}

#[test]
fn rejects_invalid_palette_and_transparency() {
    let limits = Limits::default();
    let indexed_scan = filtered_scanlines(&[vec![0]], 1, &[]);
    let gray_scan = filtered_scanlines(&[vec![0]], 1, &[]);
    let rgb_scan = filtered_scanlines(&[vec![0, 0, 0]], 3, &[]);
    let rgba_scan = filtered_scanlines(&[vec![0, 0, 0, 0]], 4, &[]);

    // Missing PLTE for color type 3.
    let missing_plte = png_from_chunks(&[
        chunk(b"IHDR", &ihdr_data(1, 1, 8, 3)),
        chunk(b"IDAT", &stored_zlib(&indexed_scan)),
        chunk(b"IEND", &[]),
    ]);
    assert!(decode_png(&missing_plte, &limits).is_err());

    // Palette index outside the table.
    let out_of_range = png_from_chunks(&[
        chunk(b"IHDR", &ihdr_data(1, 1, 8, 3)),
        chunk(b"PLTE", &[10, 20, 30]),
        chunk(
            b"IDAT",
            &stored_zlib(&filtered_scanlines(&[vec![1]], 1, &[])),
        ),
        chunk(b"IEND", &[]),
    ]);
    let error = decode_png(&out_of_range, &limits).expect_err("palette index");
    assert!(error.message().contains("palette index"));

    // Invalid PLTE lengths: empty, non-multiple of 3, more than 256 entries.
    for palette in [Vec::<u8>::new(), vec![1u8, 2], vec![0u8; 771]] {
        let png = png_from_chunks(&[
            chunk(b"IHDR", &ihdr_data(1, 1, 8, 3)),
            chunk(b"PLTE", &palette),
            chunk(b"IDAT", &stored_zlib(&indexed_scan)),
            chunk(b"IEND", &[]),
        ]);
        let error = decode_png(&png, &limits).expect_err("invalid palette length");
        assert!(error.message().contains("PLTE"));
    }

    // PLTE is invalid for grayscale color types.
    let gray_palette = png_from_chunks(&[
        chunk(b"IHDR", &ihdr_data(1, 1, 8, 0)),
        chunk(b"PLTE", &[1, 2, 3]),
        chunk(b"IDAT", &stored_zlib(&gray_scan)),
        chunk(b"IEND", &[]),
    ]);
    let error = decode_png(&gray_palette, &limits).expect_err("gray palette");
    assert!(error.message().contains("grayscale"));

    // PLTE must precede IDAT.
    let late_palette = png_from_chunks(&[
        chunk(b"IHDR", &ihdr_data(1, 1, 8, 3)),
        chunk(b"IDAT", &stored_zlib(&indexed_scan)),
        chunk(b"PLTE", &[1, 2, 3]),
        chunk(b"IEND", &[]),
    ]);
    assert!(decode_png(&late_palette, &limits).is_err());

    // tRNS is invalid for color types that already carry alpha.
    let rgba_trns = png_from_chunks(&[
        chunk(b"IHDR", &ihdr_data(1, 1, 8, 6)),
        chunk(b"tRNS", &[0, 0]),
        chunk(b"IDAT", &stored_zlib(&rgba_scan)),
        chunk(b"IEND", &[]),
    ]);
    let error = decode_png(&rgba_trns, &limits).expect_err("rgba trns");
    assert!(error.message().contains("alpha"));

    // tRNS with wrong length for grayscale and truecolor.
    let short_gray_trns = png_from_chunks(&[
        chunk(b"IHDR", &ihdr_data(1, 1, 8, 0)),
        chunk(b"tRNS", &[0]),
        chunk(b"IDAT", &stored_zlib(&gray_scan)),
        chunk(b"IEND", &[]),
    ]);
    assert!(decode_png(&short_gray_trns, &limits).is_err());

    let short_rgb_trns = png_from_chunks(&[
        chunk(b"IHDR", &ihdr_data(1, 1, 8, 2)),
        chunk(b"tRNS", &[0, 0, 0, 0]),
        chunk(b"IDAT", &stored_zlib(&rgb_scan)),
        chunk(b"IEND", &[]),
    ]);
    assert!(decode_png(&short_rgb_trns, &limits).is_err());

    // 8-bit tRNS samples may not exceed one byte.
    let wide_gray_trns = png_from_chunks(&[
        chunk(b"IHDR", &ihdr_data(1, 1, 8, 0)),
        chunk(b"tRNS", &[0x01, 0x00]),
        chunk(b"IDAT", &stored_zlib(&gray_scan)),
        chunk(b"IEND", &[]),
    ]);
    let error = decode_png(&wide_gray_trns, &limits).expect_err("wide trns");
    assert!(error.message().contains("8-bit"));

    // Indexed tRNS must follow PLTE and match its length.
    let early_trns = png_from_chunks(&[
        chunk(b"IHDR", &ihdr_data(1, 1, 8, 3)),
        chunk(b"tRNS", &[128]),
        chunk(b"PLTE", &[1, 2, 3]),
        chunk(b"IDAT", &stored_zlib(&indexed_scan)),
        chunk(b"IEND", &[]),
    ]);
    assert!(decode_png(&early_trns, &limits).is_err());

    let long_trns = png_from_chunks(&[
        chunk(b"IHDR", &ihdr_data(1, 1, 8, 3)),
        chunk(b"PLTE", &[1, 2, 3]),
        chunk(b"tRNS", &[128, 0]),
        chunk(b"IDAT", &stored_zlib(&indexed_scan)),
        chunk(b"IEND", &[]),
    ]);
    assert!(decode_png(&long_trns, &limits).is_err());

    let duplicate_trns = png_from_chunks(&[
        chunk(b"IHDR", &ihdr_data(1, 1, 8, 0)),
        chunk(b"tRNS", &[0, 0]),
        chunk(b"tRNS", &[0, 1]),
        chunk(b"IDAT", &stored_zlib(&gray_scan)),
        chunk(b"IEND", &[]),
    ]);
    let error = decode_png(&duplicate_trns, &limits).expect_err("duplicate trns");
    assert!(error.message().contains("tRNS"));
}

#[test]
fn rejects_invalid_idat_streams() {
    let limits = Limits::default();
    let rows = vec![vec![1, 2, 3, 4]];
    let scanlines = filtered_scanlines(&rows, 4, &[]);
    let zlib = stored_zlib(&scanlines);

    let separated = png_from_chunks(&[
        chunk(b"IHDR", &ihdr_data(1, 1, 8, 6)),
        chunk(b"IDAT", &zlib[..1]),
        chunk(b"tEXt", b"separator\0x"),
        chunk(b"IDAT", &zlib[1..]),
        chunk(b"IEND", &[]),
    ]);
    let error = decode_png(&separated, &limits).expect_err("non-consecutive idat");
    assert!(error.message().contains("consecutive"));

    let not_zlib = png_from_chunks(&[
        chunk(b"IHDR", &ihdr_data(1, 1, 8, 6)),
        chunk(b"IDAT", b"not zlib"),
        chunk(b"IEND", &[]),
    ]);
    assert!(decode_png(&not_zlib, &limits).is_err());

    let empty_idat = png_from_chunks(&[
        chunk(b"IHDR", &ihdr_data(1, 1, 8, 6)),
        chunk(b"IDAT", &[]),
        chunk(b"IEND", &[]),
    ]);
    assert!(decode_png(&empty_idat, &limits).is_err());

    for data in [vec![0u8, 0, 0, 0], vec![0u8, 0, 0, 0, 0, 0]] {
        let mismatch = png_from_chunks(&[
            chunk(b"IHDR", &ihdr_data(1, 1, 8, 6)),
            chunk(b"IDAT", &stored_zlib(&data)),
            chunk(b"IEND", &[]),
        ]);
        assert!(
            decode_png(&mismatch, &limits).is_err(),
            "scanline length {} must fail",
            data.len()
        );
    }

    let bad_filter = png_from_chunks(&[
        chunk(b"IHDR", &ihdr_data(1, 1, 8, 6)),
        chunk(b"IDAT", &stored_zlib(&[5, 0, 0, 0, 0])),
        chunk(b"IEND", &[]),
    ]);
    let error = decode_png(&bad_filter, &limits).expect_err("bad filter");
    assert!(
        error.message().contains("filter"),
        "unexpected message: {}",
        error.message()
    );

    // Inflated data larger than the declared image must be rejected by the cap.
    let bomb = png_from_chunks(&[
        chunk(b"IHDR", &ihdr_data(1, 1, 8, 6)),
        chunk(b"IDAT", &stored_zlib(&[0u8; 64])),
        chunk(b"IEND", &[]),
    ]);
    assert!(decode_png(&bomb, &limits).is_err());
}

#[test]
fn rejects_truncated_and_trailing_data() {
    let rows = vec![vec![1, 2, 3, 4, 5, 6, 7, 8]];
    let png = plain_png(2, 1, 8, 6, None, None, &rows);
    assert!(decode_png(&png, &Limits::default()).is_ok());

    for cut in 0..png.len() {
        let error = decode_png(&png[..cut], &Limits::default()).expect_err("truncated prefix");
        assert!(!error.message().is_empty());
    }

    let mut extended = png.clone();
    extended.push(0);
    let error = decode_png(&extended, &Limits::default()).expect_err("trailing byte");
    assert!(error.message().contains("trailing"));

    let mut bad_signature = png.clone();
    bad_signature[0] ^= 0xFF;
    assert!(decode_png(&bad_signature, &Limits::default()).is_err());
    assert!(decode_png(&[], &Limits::default()).is_err());
    assert!(decode_png(&SIGNATURE, &Limits::default()).is_err());

    let scanlines = filtered_scanlines(&rows, 4, &[]);
    let no_iend = png_from_chunks(&[
        chunk(b"IHDR", &ihdr_data(2, 1, 8, 6)),
        chunk(b"IDAT", &stored_zlib(&scanlines)),
    ]);
    assert!(decode_png(&no_iend, &Limits::default()).is_err());

    let non_empty_iend = png_from_chunks(&[
        chunk(b"IHDR", &ihdr_data(2, 1, 8, 6)),
        chunk(b"IDAT", &stored_zlib(&scanlines)),
        chunk(b"IEND", &[0]),
    ]);
    assert!(decode_png(&non_empty_iend, &Limits::default()).is_err());

    let no_idat = png_from_chunks(&[chunk(b"IHDR", &ihdr_data(2, 1, 8, 6)), chunk(b"IEND", &[])]);
    assert!(decode_png(&no_idat, &Limits::default()).is_err());

    let mut huge_length = SIGNATURE.to_vec();
    huge_length.extend_from_slice(&chunk(b"IHDR", &ihdr_data(2, 1, 8, 6)));
    huge_length.extend_from_slice(&[0xFF, 0xFF, 0xFF, 0xFF, b'I', b'D', b'A', b'T']);
    let error = decode_png(&huge_length, &Limits::default()).expect_err("huge chunk length");
    assert!(
        error.message().contains("truncated"),
        "unexpected message: {}",
        error.message()
    );
}

#[test]
fn survives_mutated_png_bytes() {
    let rows = vec![
        vec![10, 20, 30, 255, 40, 50, 60, 128],
        vec![70, 80, 90, 0, 100, 110, 120, 200],
    ];
    let png = plain_png(2, 2, 8, 6, None, None, &rows);
    let limits = Limits::default();
    let mut state = 0x9E37_79B9_7F4A_7C15u64;

    for _ in 0..2048 {
        let mut mutated = png.clone();
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        let index =
            usize::try_from((state >> 33) % u64::try_from(mutated.len()).expect("png length"))
                .expect("index fits usize");
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        mutated[index] ^= 1u8 << ((state >> 61) as u32);

        if let Ok(image) = decode_png(&mutated, &limits) {
            assert_eq!((image.width, image.height), (2, 2));
            assert_eq!(image.pixels.len(), 16);
        }
    }
}
