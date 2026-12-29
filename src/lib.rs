// SPDX-License-Identifier: GPL-3.0-or-later

//! Bounded graphics protocol support for Corvnox Terminal.
//!
//! The crate provides shared error, quota and image types plus strict bounded
//! decoders for terminal graphics payloads. It is `#![no_std]` with `alloc`,
//! forbids `unsafe`, and has no operating-system or renderer dependencies.

#![no_std]
#![forbid(unsafe_code)]
#![warn(missing_docs)]

extern crate alloc;

mod base64;
mod error;
mod iterm2;
mod kitty;
mod png;
mod sixel;
mod store;
mod types;
mod zlib;

pub use base64::decode_base64;
pub use error::GraphicsError;
pub use iterm2::{Iterm2Action, Iterm2Decoder};
pub use kitty::{
    KittyAction, KittyAnimationControl, KittyCompose, KittyDecoder, KittyDelete, KittyFrame,
    KittyOutcome, KittyPlacement, KittyPlacementOptions,
};
pub use png::decode_png;
pub use sixel::decode_sixel;
pub use store::{
    AnimationLimits, AnimationState, GraphicsOutcome, GraphicsPayload, GraphicsStore, Placement,
    PlacementMeta,
};
pub use types::{Limits, RgbaImage};
pub use zlib::inflate_zlib;
