// SPDX-License-Identifier: GPL-3.0-or-later

//! Shared sixel decoder state for validation and drawing passes.

use super::constants::{Color, MAX_COLOR_REGISTERS};
use crate::types::Limits;

pub(super) struct Decoder<'a> {
    pub(super) bytes: &'a [u8],
    pub(super) max_dimension: u64,
    pub(super) registers: [Color; MAX_COLOR_REGISTERS],
    pub(super) current: usize,
    pub(super) x: u64,
    pub(super) y: u64,
    pub(super) drawn_width: u64,
    pub(super) drawn_height: u64,
    pub(super) declared_width: u64,
    pub(super) declared_height: u64,
    pub(super) work_budget: Option<u64>,
}

impl<'a> Decoder<'a> {
    pub(super) fn new(bytes: &'a [u8], limits: &Limits) -> Self {
        Self {
            bytes,
            max_dimension: u64::from(limits.max_dimension),
            registers: [Color::BLACK; MAX_COLOR_REGISTERS],
            current: 0,
            x: 0,
            y: 0,
            drawn_width: 0,
            drawn_height: 0,
            declared_width: 0,
            declared_height: 0,
            work_budget: None,
        }
    }
}
