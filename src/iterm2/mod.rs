// SPDX-License-Identifier: GPL-3.0-or-later

//! Bounded decoder for the iTerm2 inline image protocol (`OSC 1337 ; File=...`).

mod args;
mod chunks;
mod decode;
mod decoder;
mod finish;
mod format;
mod numbers;
mod single;
mod types;

pub use decoder::Iterm2Decoder;
pub use types::Iterm2Action;
