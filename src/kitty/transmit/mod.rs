// SPDX-License-Identifier: GPL-3.0-or-later

//! Kitty image payload decoding (`f=24/32/100`, `o=z`, base64) and `a=t`/`a=T`.

mod action;
mod decode;
mod png_image;
mod raw;

pub(super) use action::transmit;
pub(super) use decode::{check_medium, decode_kitty_image};
