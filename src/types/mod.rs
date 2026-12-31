// SPDX-License-Identifier: GPL-3.0-or-later

//! Shared graphics limits and decoded image representation.

mod image;
mod limits;
#[cfg(test)]
mod tests;

pub use image::RgbaImage;
pub use limits::Limits;
