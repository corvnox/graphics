// SPDX-License-Identifier: GPL-3.0-or-later

//! Bounded sixel graphics decoding.

mod color;
mod constants;
mod decode;
mod draw;
mod numbers;
mod paint;
mod parse;
mod raster;
mod size;
mod state;

pub use decode::decode_sixel;
