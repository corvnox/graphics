// SPDX-License-Identifier: GPL-3.0-or-later

//! Shared sixel pixel and palette assertions.

use corvnox_graphics::RgbaImage;

pub(super) fn pixel(image: &RgbaImage, x: u32, y: u32) -> [u8; 4] {
    assert!(x < image.width && y < image.height, "pixel out of bounds");
    let offset = ((y * image.width + x) * 4) as usize;
    image.pixels[offset..offset + 4]
        .try_into()
        .expect("four channel pixel")
}

pub(super) const RED: [u8; 4] = [255, 0, 0, 255];
pub(super) const GREEN: [u8; 4] = [0, 255, 0, 255];
pub(super) const BLUE: [u8; 4] = [0, 0, 255, 255];
pub(super) const BLACK: [u8; 4] = [0, 0, 0, 255];
pub(super) const TRANSPARENT: [u8; 4] = [0, 0, 0, 0];
