// SPDX-License-Identifier: GPL-3.0-or-later

//! Bounded, strict Base64 decoding for graphics protocol payloads.

mod alphabet;
mod decode;
mod validate;

pub use decode::decode_base64;

#[cfg(test)]
mod tests;
