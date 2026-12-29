// SPDX-License-Identifier: GPL-3.0-or-later

//! Bounded kitty graphics protocol (APC `G`) decoder.
//!
//! Responsibility folder split per RFMT: control parsing, chunked decoding,
//! transmission, placement, deletion, queries and animation commands all live
//! in cohesive sibling files. The decoder never touches the filesystem, shared
//! memory, the renderer or an image store.

mod animation;
mod control;
mod decoder;
mod delete;
mod keys;
mod place;
mod query;
mod replies;
mod transmit;
mod types;

pub use decoder::KittyDecoder;
pub use types::{
    KittyAction, KittyAnimationControl, KittyCompose, KittyDelete, KittyFrame, KittyOutcome,
    KittyPlacement, KittyPlacementOptions,
};
