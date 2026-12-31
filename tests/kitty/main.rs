// SPDX-License-Identifier: GPL-3.0-or-later

//! Public API tests for the bounded kitty graphics decoder.

mod base64;
mod chunk_limits;
mod chunks;
mod command_errors;
mod delete;
mod image_errors;
mod leading_g;
mod placement;
mod png_builder;
mod protocol;
mod query;
mod transmit_png_zlib;
mod transmit_raw;
mod unknown_keys;
