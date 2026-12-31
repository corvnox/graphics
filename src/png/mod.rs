// SPDX-License-Identifier: GPL-3.0-or-later

//! Bounded PNG (ISO/IEC 15948) decoding to RGBA8.

mod bytes;
mod chunk;
mod chunks;
mod convert;
mod crc;
mod decode;
mod filter;
mod header;
mod layout;
mod plte;
mod sample;
mod state;
mod trns;
mod unfilter;

pub use decode::decode_png;
