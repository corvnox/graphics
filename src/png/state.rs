// SPDX-License-Identifier: GPL-3.0-or-later

//! Accumulated PNG chunk-decoding state.

use alloc::vec::Vec;

use super::header::Header;

pub(super) struct DecodeState {
    pub(super) header: Option<Header>,
    pub(super) palette: Option<Vec<[u8; 4]>>,
    pub(super) trns_gray: Option<u16>,
    pub(super) trns_rgb: Option<(u16, u16, u16)>,
    pub(super) has_trns: bool,
    pub(super) idat: Vec<u8>,
    pub(super) seen_idat: bool,
    pub(super) idat_closed: bool,
    pub(super) seen_iend: bool,
}

impl DecodeState {
    pub(super) fn new() -> Self {
        Self {
            header: None,
            palette: None,
            trns_gray: None,
            trns_rgb: None,
            has_trns: false,
            idat: Vec::new(),
            seen_idat: false,
            idat_closed: false,
            seen_iend: false,
        }
    }
}
