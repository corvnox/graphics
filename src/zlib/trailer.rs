// SPDX-License-Identifier: GPL-3.0-or-later

//! RFC 1950 zlib trailer and Adler-32 verification.

use super::adler::Adler32;
use super::bits::BitReader;
use super::error::error;
use crate::error::GraphicsError;

pub(super) fn verify(reader: &mut BitReader<'_>, adler: &Adler32) -> Result<(), GraphicsError> {
    let expected_adler = match reader.remaining_bytes()? {
        4 => {
            let mut bytes = [0u8; 4];
            for byte in &mut bytes {
                *byte = reader.read_aligned_byte()?;
            }
            u32::from_be_bytes(bytes)
        }
        0..=3 => return Err(error("zlib stream is missing Adler-32 checksum")),
        _ => return Err(error("trailing data after zlib stream")),
    };

    if adler.finish() != expected_adler {
        return Err(error("zlib Adler-32 checksum mismatch"));
    }
    Ok(())
}
