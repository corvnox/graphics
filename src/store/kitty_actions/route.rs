// SPDX-License-Identifier: GPL-3.0-or-later

//! Kitty payload decoding and action-loop routing.

use super::super::replies::{is_error_reply, kitty_error_from_reply};
use super::super::state::GraphicsStore;
use super::super::types::GraphicsOutcome;

impl GraphicsStore {
    /// Routes and applies a kitty graphics payload.
    pub(crate) fn handle_kitty(&mut self, payload: &[u8], row: u32, col: u32) -> GraphicsOutcome {
        let limits = self.limits;
        let cell_width = self.cell_width;
        let cell_height = self.cell_height;
        let kitty_outcome = self.kitty.handle(payload, &limits, cell_width, cell_height);

        let mut replies = kitty_outcome.replies;
        let mut changed = false;
        if let Some(reply) = replies.iter().find(|reply| is_error_reply(reply)) {
            self.last_error = Some(kitty_error_from_reply(reply));
        }
        let options = kitty_outcome.options;
        for action in kitty_outcome.actions {
            changed |= self.apply_action(action, options, row, col, &mut replies);
        }

        let changed = changed || !replies.is_empty();
        GraphicsOutcome { changed, replies }
    }
}
