// SPDX-License-Identifier: GPL-3.0-or-later

//! Mutated and pseudo-random input resilience tests.

use super::vectors::{DYNAMIC_ZLIB, FIXED_ZLIB, MULTI_ZLIB, STORED_ZLIB};
use corvnox_graphics::inflate_zlib;

#[test]
pub(super) fn survives_mutated_and_pseudo_random_inputs() {
    const CAP: usize = 512;

    for stream in [STORED_ZLIB, FIXED_ZLIB, DYNAMIC_ZLIB, MULTI_ZLIB] {
        for index in 0..stream.len() {
            for bit in 0..8u32 {
                let mut mutated = stream.to_vec();
                mutated[index] ^= 1u8 << bit;
                if let Ok(output) = inflate_zlib(&mutated, CAP) {
                    assert!(output.len() <= CAP);
                }
            }
        }
    }

    let mut state = 0x9E37_79B9_7F4A_7C15u64;
    for len in 0..128 {
        let mut input = vec![0x78u8, 0x9c];
        for _ in 0..len {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            input.push((state >> 33) as u8);
        }
        if let Ok(output) = inflate_zlib(&input, CAP) {
            assert!(output.len() <= CAP);
        }
    }
}
