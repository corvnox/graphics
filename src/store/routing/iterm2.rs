// SPDX-License-Identifier: GPL-3.0-or-later

//! iTerm2 payload routing.

use super::super::state::GraphicsStore;
use super::super::types::GraphicsOutcome;
use crate::iterm2::Iterm2Action;

impl GraphicsStore {
    /// Routes and applies an iTerm2 payload.
    pub(crate) fn handle_iterm2(&mut self, payload: &[u8], row: u32, col: u32) -> GraphicsOutcome {
        let limits = self.limits;
        let cell_width = self.cell_width;
        let cell_height = self.cell_height;
        let action = match self
            .iterm2
            .handle(payload, &limits, cell_width, cell_height)
        {
            Ok(action) => action,
            Err(error) => {
                self.last_error = Some(error);
                return GraphicsOutcome::default();
            }
        };

        let Some(action) = action else {
            return GraphicsOutcome::default();
        };
        match action {
            Iterm2Action::Ignore => GraphicsOutcome::default(),
            Iterm2Action::Display { image, cols, rows } => {
                self.display_image(image, row, col, cols, rows)
            }
        }
    }
}
