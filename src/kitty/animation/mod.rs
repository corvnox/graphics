// SPDX-License-Identifier: GPL-3.0-or-later

//! Kitty animation command decoding: `a=f` frames, `a=a` control, `a=c` compose.

mod compose;
mod frame;
mod playback;

pub(super) use compose::compose;
pub(super) use frame::frame;
pub(super) use playback::control_animation;
