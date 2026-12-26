// SPDX-License-Identifier: GPL-3.0-or-later

//! Public API tests for the bounded zlib/DEFLATE decoder.

use corvnox_graphics::inflate_zlib;

const STORED_ZLIB: &[u8] = &[
    0x78, 0x01, 0x01, 0x17, 0x00, 0xe8, 0xff, 0x68, 0x65, 0x6c, 0x6c, 0x6f, 0x20, 0x73, 0x74, 0x6f,
    0x72, 0x65, 0x64, 0x20, 0x7a, 0x6c, 0x69, 0x62, 0x20, 0x62, 0x6c, 0x6f, 0x63, 0x6b, 0x6a, 0x15,
    0x08, 0xc2,
];

const STORED_PLAIN: &[u8] = b"hello stored zlib block";

const FIXED_ZLIB: &[u8] = &[
    0x78, 0x01, 0x4b, 0xcb, 0xac, 0x48, 0x4d, 0x51, 0xc8, 0x28, 0x4d, 0x4b, 0xcb, 0x4d, 0xcc, 0xb3,
    0x52, 0x28, 0xc9, 0x48, 0x55, 0x28, 0x2c, 0xcd, 0x4c, 0xce, 0x56, 0x48, 0x2a, 0xca, 0x2f, 0xcf,
    0x53, 0x48, 0xcb, 0xaf, 0x50, 0xc8, 0x2a, 0xcd, 0x2d, 0x28, 0x56, 0xc8, 0x2f, 0x4b, 0x2d, 0x02,
    0x4b, 0xe7, 0x24, 0x56, 0x55, 0x2a, 0xa4, 0xe4, 0xa7, 0x2b, 0x18, 0x18, 0x1a, 0x19, 0x9b, 0x98,
    0x9a, 0x99, 0x5b, 0x58, 0x02, 0x00, 0x70, 0xff, 0x17, 0x96,
];

const FIXED_PLAIN: &[u8] = b"fixed huffman: the quick brown fox jumps over the lazy dog 0123456789";

const DYNAMIC_ZLIB: &[u8] = &[
    0x78, 0x9c, 0xed, 0xcc, 0xc9, 0x01, 0x80, 0x20, 0x0c, 0x04, 0xc0, 0x56, 0xd2, 0x5a, 0x80, 0x20,
    0xc8, 0x29, 0x06, 0x15, 0xab, 0xb7, 0x0d, 0x1f, 0x3b, 0x05, 0x8c, 0x5b, 0x95, 0x4b, 0xb4, 0x14,
    0xa6, 0xf7, 0x85, 0x2b, 0x99, 0xdc, 0x6c, 0xa2, 0x21, 0x5d, 0x58, 0xc5, 0x51, 0x67, 0x55, 0x19,
    0x95, 0xd8, 0x58, 0x27, 0x7e, 0x0b, 0x71, 0x4f, 0xb9, 0xd4, 0xd6, 0x8f, 0x71, 0xea, 0xbc, 0xee,
    0x67, 0xbd, 0xe4, 0x30, 0x60, 0xc0, 0x80, 0x01, 0x03, 0x06, 0x0c, 0x18, 0x30, 0x60, 0xc0, 0x80,
    0xe1, 0x37, 0xc3, 0x07, 0xbf, 0x96, 0x13, 0x84,
];

const MULTI_ZLIB: &[u8] = &[
    0x78, 0x9c, 0x4a, 0xcb, 0x2c, 0x2a, 0x2e, 0x51, 0x28, 0x48, 0x2c, 0x2a, 0x51, 0xc8, 0x4f, 0x53,
    0xc8, 0x2d, 0xcd, 0x29, 0xc9, 0x54, 0x48, 0xca, 0xc9, 0x4f, 0xce, 0x56, 0x28, 0x2e, 0x29, 0x4a,
    0x4d, 0xcc, 0x55, 0x48, 0xc3, 0xad, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xa3, 0x96, 0x82, 0xe2,
    0xd4, 0xe4, 0xfc, 0xbc, 0x14, 0x88, 0x8a, 0xf2, 0xcc, 0x92, 0x0c, 0x85, 0xe2, 0xca, 0xbc, 0x64,
    0x85, 0xb4, 0x9c, 0xd2, 0xe2, 0x0c, 0x9a, 0xc8, 0x01, 0x00, 0x62, 0x01, 0x5a, 0x91,
];

const EMPTY_ZLIB: &[u8] = &[0x78, 0x9c, 0x03, 0x00, 0x00, 0x00, 0x00, 0x01];

const CODE_LENGTH_ORDER: [usize; 19] = [
    16, 17, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15,
];

fn dynamic_plain() -> Vec<u8> {
    b"dynamic huffman block repeated pattern abcdefghijklmnopqrstuvwxyz ".repeat(50)
}

fn multi_plain() -> Vec<u8> {
    let mut plain = Vec::new();
    for _ in 0..4 {
        plain.extend_from_slice(b"first part of multi block stream ");
    }
    for _ in 0..4 {
        plain.extend_from_slice(b"second part with sync flush ");
    }
    plain
}

/// Minimal LSB-first bit writer used to construct hostile and edge streams.
struct BitWriter {
    bytes: Vec<u8>,
    current: u8,
    used: u32,
}

impl BitWriter {
    fn new() -> Self {
        Self {
            bytes: Vec::new(),
            current: 0,
            used: 0,
        }
    }

    fn write_bit(&mut self, bit: u32) {
        if bit & 1 != 0 {
            self.current |= 1u8 << self.used;
        }
        self.used += 1;
        if self.used == 8 {
            self.bytes.push(self.current);
            self.current = 0;
            self.used = 0;
        }
    }

    fn write_bits(&mut self, value: u32, count: u32) {
        for shift in 0..count {
            self.write_bit((value >> shift) & 1);
        }
    }

    fn write_code(&mut self, code: u32, length: u32) {
        for shift in (0..length).rev() {
            self.write_bit((code >> shift) & 1);
        }
    }

    fn align(&mut self) {
        if self.used != 0 {
            self.bytes.push(self.current);
            self.current = 0;
            self.used = 0;
        }
    }

    fn write_aligned_bytes(&mut self, bytes: &[u8]) {
        self.align();
        self.bytes.extend_from_slice(bytes);
    }

    fn finish(mut self, adler: u32) -> Vec<u8> {
        self.align();
        self.bytes.extend_from_slice(&adler.to_be_bytes());
        self.bytes
    }
}

fn zlib_stream(bits: BitWriter, adler: u32) -> Vec<u8> {
    let mut stream = vec![0x78, 0x01];
    stream.extend_from_slice(&bits.finish(adler));
    stream
}

fn adler32(data: &[u8]) -> u32 {
    let mut low = 1u32;
    let mut high = 0u32;
    for &byte in data {
        low = (low + u32::from(byte)) % 65_521;
        high = (high + low) % 65_521;
    }
    (high << 16) | low
}

fn write_fixed_symbol(writer: &mut BitWriter, symbol: u16) {
    match symbol {
        0..=143 => writer.write_code(0x30 + u32::from(symbol), 8),
        144..=255 => writer.write_code(0x190 + u32::from(symbol - 144), 9),
        256..=279 => writer.write_code(u32::from(symbol - 256), 7),
        280..=287 => writer.write_code(0xC0 + u32::from(symbol - 280), 8),
        _ => panic!("symbol {symbol} is not part of the fixed alphabet"),
    }
}

fn start_fixed_block(writer: &mut BitWriter) {
    writer.write_bits(1, 1);
    writer.write_bits(1, 2);
}

fn start_dynamic_block(
    writer: &mut BitWriter,
    literal_count: usize,
    distance_count: usize,
    code_lengths: &[u8; 19],
    code_length_count: usize,
) {
    writer.write_bits(1, 1);
    writer.write_bits(2, 2);
    writer.write_bits(
        u32::try_from(literal_count - 257).expect("literal header"),
        5,
    );
    writer.write_bits(
        u32::try_from(distance_count - 1).expect("distance header"),
        5,
    );
    writer.write_bits(
        u32::try_from(code_length_count - 4).expect("code length header"),
        4,
    );
    for &symbol in &CODE_LENGTH_ORDER[..code_length_count] {
        writer.write_bits(u32::from(code_lengths[symbol]), 3);
    }
}

#[test]
fn decodes_stored_block() {
    let output = inflate_zlib(STORED_ZLIB, STORED_PLAIN.len()).expect("stored block");
    assert_eq!(output, STORED_PLAIN);
}

#[test]
fn decodes_fixed_huffman_block() {
    let output = inflate_zlib(FIXED_ZLIB, FIXED_PLAIN.len()).expect("fixed block");
    assert_eq!(output, FIXED_PLAIN);
}

#[test]
fn decodes_dynamic_huffman_block() {
    let expected = dynamic_plain();
    let output = inflate_zlib(DYNAMIC_ZLIB, expected.len()).expect("dynamic block");
    assert_eq!(output, expected);
}

#[test]
fn decodes_multiple_blocks() {
    let expected = multi_plain();
    let output = inflate_zlib(MULTI_ZLIB, expected.len()).expect("multiple blocks");
    assert_eq!(output, expected);
}

#[test]
fn decodes_empty_stream_with_zero_limit() {
    assert_eq!(
        inflate_zlib(EMPTY_ZLIB, 0).expect("empty stream"),
        Vec::<u8>::new()
    );
}

#[test]
fn rejects_bad_zlib_headers() {
    // Truncated header.
    assert!(inflate_zlib(&[], 64).is_err());
    assert!(inflate_zlib(&[0x78], 64).is_err());

    // Method 9 with a valid FCHECK so the method check is reached first.
    assert!(inflate_zlib(&[0x79, 0x18, 0x00], 64).is_err());

    // CINFO 8 (32 KiB window) with a valid FCHECK.
    assert!(inflate_zlib(&[0x88, 0x1c, 0x00], 64).is_err());

    // FCHECK does not satisfy the multiple-of-31 header rule.
    assert!(inflate_zlib(&[0x78, 0x00, 0x00], 64).is_err());

    // FDICT set with a valid FCHECK.
    assert!(inflate_zlib(&[0x78, 0xbb, 0x00], 64).is_err());
}

#[test]
fn rejects_bad_adler32_checksum() {
    let mut corrupt = STORED_ZLIB.to_vec();
    let last = corrupt.last_mut().expect("non-empty stream");
    *last ^= 0x01;
    let error = inflate_zlib(&corrupt, 1024).expect_err("corrupt checksum");
    assert!(error.message().contains("Adler"));

    let mut zeroed = FIXED_ZLIB.to_vec();
    let checksum_start = zeroed.len() - 4;
    zeroed[checksum_start..].fill(0);
    assert!(inflate_zlib(&zeroed, 1024).is_err());
}

#[test]
fn rejects_truncated_streams() {
    for stream in [STORED_ZLIB, FIXED_ZLIB, DYNAMIC_ZLIB, MULTI_ZLIB] {
        for cut in 0..stream.len() {
            assert!(
                inflate_zlib(&stream[..cut], 1 << 20).is_err(),
                "prefix of length {cut} must be rejected"
            );
        }
    }
}

#[test]
fn rejects_trailing_bytes_after_stream() {
    for extra in [&[0u8][..], &[0, 0, 0, 0][..], &[0xff; 16][..]] {
        let mut with_trailing = STORED_ZLIB.to_vec();
        with_trailing.extend_from_slice(extra);
        assert!(
            inflate_zlib(&with_trailing, 1024).is_err(),
            "trailing bytes must be rejected"
        );
    }

    let mut concatenated = STORED_ZLIB.to_vec();
    concatenated.extend_from_slice(FIXED_ZLIB);
    assert!(inflate_zlib(&concatenated, 1024).is_err());
}

#[test]
fn enforces_max_output_limit() {
    let stored = inflate_zlib(STORED_ZLIB, STORED_PLAIN.len()).expect("exact stored cap");
    assert_eq!(stored, STORED_PLAIN);
    assert!(inflate_zlib(STORED_ZLIB, STORED_PLAIN.len() - 1).is_err());
    assert!(inflate_zlib(STORED_ZLIB, 0).is_err());

    let fixed = inflate_zlib(FIXED_ZLIB, FIXED_PLAIN.len()).expect("exact fixed cap");
    assert_eq!(fixed, FIXED_PLAIN);
    assert!(inflate_zlib(FIXED_ZLIB, FIXED_PLAIN.len() - 1).is_err());

    let expected = dynamic_plain();
    let dynamic = inflate_zlib(DYNAMIC_ZLIB, expected.len()).expect("exact dynamic cap");
    assert_eq!(dynamic, expected);
    assert!(inflate_zlib(DYNAMIC_ZLIB, expected.len() - 1).is_err());
}

#[test]
fn decodes_overlapping_backreference_and_bounds_expansion() {
    let expected = vec![b'a'; 259];

    let mut writer = BitWriter::new();
    start_fixed_block(&mut writer);
    write_fixed_symbol(&mut writer, u16::from(b'a'));
    write_fixed_symbol(&mut writer, 285); // Length 258.
    writer.write_code(0, 5); // Distance code 0, distance 1.
    write_fixed_symbol(&mut writer, 256); // End of block.

    let stream = zlib_stream(writer, adler32(&expected));
    assert_eq!(
        inflate_zlib(&stream, expected.len()).expect("exact bound"),
        expected
    );
    assert!(inflate_zlib(&stream, expected.len() - 1).is_err());
    assert!(inflate_zlib(&stream, 16).is_err());
    assert!(inflate_zlib(&stream, 0).is_err());
}

#[test]
fn rejects_hostile_deflate_streams() {
    // Invalid block type 3.
    let mut writer = BitWriter::new();
    writer.write_bits(1, 1);
    writer.write_bits(3, 2);
    assert!(inflate_zlib(&zlib_stream(writer, 0), 1024).is_err());

    // Stored block with LEN/NLEN mismatch.
    let mut writer = BitWriter::new();
    writer.write_bits(1, 1);
    writer.write_bits(0, 2);
    writer.write_aligned_bytes(&[0x01, 0x00, 0x00, 0x00]);
    writer.write_aligned_bytes(b"a");
    assert!(inflate_zlib(&zlib_stream(writer, adler32(b"a")), 1024).is_err());

    // Stored block whose declared length exceeds the available input.
    let truncated_stored = [0x78, 0x01, 0x01, 0x05, 0x00, 0xfa, 0xff, b'a', b'b'];
    let error = inflate_zlib(&truncated_stored, 1024).expect_err("truncated stored block");
    assert!(error.message().contains("truncated"));

    // Fixed block using reserved literal/length symbol 286.
    let mut writer = BitWriter::new();
    start_fixed_block(&mut writer);
    write_fixed_symbol(&mut writer, 286);
    write_fixed_symbol(&mut writer, 256);
    assert!(inflate_zlib(&zlib_stream(writer, adler32(&[])), 1024).is_err());

    // Fixed block using reserved distance code 30.
    let mut writer = BitWriter::new();
    start_fixed_block(&mut writer);
    write_fixed_symbol(&mut writer, u16::from(b'a'));
    write_fixed_symbol(&mut writer, 257);
    writer.write_code(30, 5);
    write_fixed_symbol(&mut writer, 256);
    assert!(inflate_zlib(&zlib_stream(writer, adler32(b"aaaa")), 1024).is_err());

    // Backreference reaching before the start of the produced output.
    let mut writer = BitWriter::new();
    start_fixed_block(&mut writer);
    write_fixed_symbol(&mut writer, u16::from(b'a'));
    write_fixed_symbol(&mut writer, 257);
    writer.write_code(1, 5); // Distance code 1, base distance 2.
    write_fixed_symbol(&mut writer, 256);
    assert!(inflate_zlib(&zlib_stream(writer, adler32(b"aaaa")), 1024).is_err());

    // Dynamic block whose literal/length table is oversubscribed.
    let mut writer = BitWriter::new();
    let mut code_lengths = [0u8; 19];
    code_lengths[1] = 1;
    code_lengths[18] = 1;
    start_dynamic_block(&mut writer, 257, 1, &code_lengths, 18);
    for _ in 0..258 {
        writer.write_code(0, 1); // Symbol 1 repeated 258 times.
    }
    assert!(inflate_zlib(&zlib_stream(writer, 0), 1024).is_err());

    // Dynamic block starting with a repeat-previous-length symbol.
    let mut writer = BitWriter::new();
    let mut code_lengths = [0u8; 19];
    code_lengths[1] = 1;
    code_lengths[16] = 1;
    start_dynamic_block(&mut writer, 257, 1, &code_lengths, 18);
    writer.write_code(1, 1); // Symbol 16.
    writer.write_bits(0, 2);
    assert!(inflate_zlib(&zlib_stream(writer, 0), 1024).is_err());

    // Dynamic block where a repeat overflows the declared length table.
    let mut writer = BitWriter::new();
    let mut code_lengths = [0u8; 19];
    code_lengths[1] = 1;
    code_lengths[18] = 1;
    start_dynamic_block(&mut writer, 257, 1, &code_lengths, 18);
    writer.write_code(1, 1); // Symbol 18.
    writer.write_bits(127, 7); // Repeat 138 zeroes.
    writer.write_code(1, 1); // Symbol 18 again.
    writer.write_bits(127, 7); // Exceeds 258 entries.
    assert!(inflate_zlib(&zlib_stream(writer, 0), 1024).is_err());

    // Dynamic block whose literal/length table lacks the end-of-block symbol.
    let mut writer = BitWriter::new();
    let mut code_lengths = [0u8; 19];
    code_lengths[0] = 1;
    code_lengths[1] = 1;
    start_dynamic_block(&mut writer, 257, 1, &code_lengths, 18);
    for _ in 0..258 {
        writer.write_code(0, 1); // Symbol 0 sets every length to zero.
    }
    assert!(inflate_zlib(&zlib_stream(writer, 0), 1024).is_err());
}

#[test]
fn survives_mutated_and_pseudo_random_inputs() {
    const CAP: usize = 512;

    for stream in [STORED_ZLIB, FIXED_ZLIB, DYNAMIC_ZLIB, MULTI_ZLIB] {
        for index in 0..stream.len() {
            for bit in 0..8u32 {
                let mut mutated = stream.to_vec();
                mutated[index] ^= 1u8 << bit;
                if let Ok(output) = inflate_zlib(&mutated, CAP) {
                    assert!(output.len() <= CAP);
                }
            }
        }
    }

    let mut state = 0x9E37_79B9_7F4A_7C15u64;
    for len in 0..128 {
        let mut input = vec![0x78u8, 0x9c];
        for _ in 0..len {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            input.push((state >> 33) as u8);
        }
        if let Ok(output) = inflate_zlib(&input, CAP) {
            assert!(output.len() <= CAP);
        }
    }
}
