// SPDX-License-Identifier: GPL-3.0-or-later

//! Stored frame and image state types.

use alloc::collections::BTreeMap;
use core::cell::Cell;

use super::animation::AnimationData;
use crate::types::RgbaImage;

/// One stored frame; frame number 1 is the root/base frame.
#[derive(Debug)]
pub(crate) struct StoredFrame {
    pub(crate) image: RgbaImage,
    pub(crate) gap_ms: i32,
    pub(crate) transient: bool,
}

/// A decoded image stored with its frames, byte size and LRU timestamp.
#[derive(Debug)]
pub(crate) struct StoredImage {
    pub(crate) frames: BTreeMap<u32, StoredFrame>,
    pub(crate) current_frame: u32,
    pub(crate) bytes: usize,
    pub(crate) last_used: Cell<u64>,
    pub(crate) animation: AnimationData,
}
