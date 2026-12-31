// SPDX-License-Identifier: GPL-3.0-or-later

//! Sixel payload routing.

use super::super::state::GraphicsStore;
use super::super::types::GraphicsOutcome;
use crate::sixel::decode_sixel;

impl GraphicsStore {
    /// Routes and applies a sixel payload.
    pub(crate) fn handle_sixel(
        &mut self,
        params: [u32; 3],
        payload: &[u8],
        row: u32,
        col: u32,
    ) -> GraphicsOutcome {
        let limits = self.limits;
        match decode_sixel(params, payload, &limits) {
            Ok(image) => self.display_image(image, row, col, None, None),
            Err(error) => {
                self.last_error = Some(error);
                GraphicsOutcome::default()
            }
        }
    }
}
