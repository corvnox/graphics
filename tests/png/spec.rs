// SPDX-License-Identifier: GPL-3.0-or-later

//! PNG image specification builder helpers.

use super::checksum::{chunk, stored_zlib};
use super::chunks::{ihdr_data, png_from_chunks};
use super::scanlines::filtered_scanlines;

pub(super) struct PngSpec<'a> {
    pub(super) width: u32,
    pub(super) height: u32,
    pub(super) bit_depth: u8,
    pub(super) color_type: u8,
    pub(super) palette: Option<&'a [u8]>,
    pub(super) trns: Option<&'a [u8]>,
    pub(super) scanlines: &'a [u8],
}

impl PngSpec<'_> {
    pub(super) fn build(&self) -> Vec<u8> {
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
pub(super) fn plain_png(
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

pub(super) fn minimal_png(width: u32, height: u32, depth: u8, color_type: u8) -> Vec<u8> {
    png_from_chunks(&[
        chunk(b"IHDR", &ihdr_data(width, height, depth, color_type)),
        chunk(b"IDAT", &stored_zlib(&[])),
        chunk(b"IEND", &[]),
    ])
}
