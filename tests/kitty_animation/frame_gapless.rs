// SPDX-License-Identifier: GPL-3.0-or-later

//! Gapless frame chain and huge elapsed tick tests.

use super::protocol::kitty;
use corvnox_graphics::{GraphicsStore, Limits};

#[test]
pub(super) fn gapless_frame_chains_stay_bounded() {
    // Gapless frame chains and huge elapsed ticks stay bounded.
    let mut gapless = GraphicsStore::new(Limits::default());
    kitty(&mut gapless, "a=t,f=32,s=1,v=1,i=1", &[0, 0, 0, 255], 0, 0);
    kitty(
        &mut gapless,
        "a=f,i=1,f=32,s=1,v=1,z=-1",
        &[1, 0, 0, 255],
        0,
        0,
    );
    kitty(
        &mut gapless,
        "a=f,i=1,f=32,s=1,v=1,z=-1",
        &[2, 0, 0, 255],
        0,
        0,
    );
    kitty(&mut gapless, "a=a,i=1,s=3", &[], 0, 0);
    let _ = gapless.tick_ms(u64::MAX);
    assert!(gapless.current_frame_number(1).is_some());
    assert!(gapless.image_frame(1, u64::MAX).is_some());
}
