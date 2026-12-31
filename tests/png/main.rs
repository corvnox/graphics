// SPDX-License-Identifier: GPL-3.0-or-later

//! Public API tests for the bounded PNG decoder.

mod checksum;
mod chunk_crc;
mod chunk_structure;
mod chunks;
mod color_types;
mod filters;
mod framing;
mod idat_chunks;
mod idat_errors;
mod inspect;
mod invalid_headers;
mod limits;
mod mutation;
mod palette;
mod scanlines;
mod sixteen_bit;
mod spec;
mod transparency;
