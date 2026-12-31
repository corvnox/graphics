// SPDX-License-Identifier: GPL-3.0-or-later

//! PNG pixel and chunk offset inspection helpers.

use super::checksum::SIGNATURE;
use corvnox_graphics::RgbaImage;

pub(super) fn pixel(image: &RgbaImage, x: u32, y: u32) -> [u8; 4] {
    assert!(x < image.width && y < image.height, "pixel out of bounds");
    let offset = ((y * image.width + x) * 4) as usize;
    image.pixels[offset..offset + 4]
        .try_into()
        .expect("four channel pixel")
}

pub(super) fn chunk_offset(png: &[u8], kind: &[u8; 4]) -> usize {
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
