// SPDX-License-Identifier: GPL-3.0-or-later

//! Bounded, strict zlib (RFC 1950) and DEFLATE (RFC 1951) decompression.

mod adler;
mod bits;
mod blocks;
mod constants;
mod error;
mod header;
mod huffman;
mod inflate;
mod output;
mod symbols;
mod tables;
mod trailer;

pub use inflate::inflate_zlib;
