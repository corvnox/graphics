// SPDX-License-Identifier: GPL-3.0-or-later

//! Kitty animation frame decoder input bound tests.

use super::encoding::ESC_G;
use super::protocol::{decoder_raw, reply_text};
use corvnox_graphics::Limits;

#[test]
pub(super) fn frame_decoder_input_bounds() {
    let limits = Limits::default();
    let mut decoder = corvnox_graphics::KittyDecoder::new();

    // Huge dimensions are rejected before allocation.
    let out = decoder_raw(
        &mut decoder,
        b"a=f,i=1,f=24,s=4294967295,v=4294967295;AAAA",
        &limits,
    );
    assert!(out.actions.is_empty());
    assert!(
        out.replies
            .iter()
            .any(|reply| reply_text(reply).contains("EINVAL")
                || reply_text(reply).contains("ENOSPC"))
    );

    // Frame with missing image id and negative frame offset report errors.
    let out = decoder_raw(&mut decoder, b"a=f,f=32,s=1,v=1;AAAA", &limits);
    assert!(
        out.replies
            .iter()
            .any(|reply| reply_text(reply).contains("EINVAL"))
    );
    let out = decoder_raw(&mut decoder, b"a=f,i=1,f=32,s=1,v=1,x=-1;AAAA", &limits);
    assert!(
        out.replies
            .iter()
            .any(|reply| reply_text(reply).contains("EINVAL"))
    );
    assert!(out.replies[0].starts_with(ESC_G));
}
