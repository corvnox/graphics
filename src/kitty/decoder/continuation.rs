// SPDX-License-Identifier: GPL-3.0-or-later

//! Kitty chunked transmission continuation handling.

use super::super::control::Control;
use super::super::replies::{Failure, error_outcome};
use super::super::types::KittyOutcome;
use super::state::KittyDecoder;
use crate::types::Limits;

impl KittyDecoder {
    /// Handles a continuation chunk (`m` present, no command keys).
    pub(super) fn handle_continuation(
        &mut self,
        control: Control,
        data: &[u8],
        limits: &Limits,
        cell_width: u32,
        cell_height: u32,
    ) -> KittyOutcome {
        let key = if control.has_id {
            control.image_id.unwrap_or(0)
        } else {
            match self.active {
                Some(key) => key,
                None => {
                    return error_outcome(
                        control.image_id.unwrap_or(0),
                        Failure::new("EINVAL", "no chunked transfer in progress"),
                        control.quiet,
                    );
                }
            }
        };
        let id = control.image_id.unwrap_or(key);
        let Some(pending) = self.pending.get_mut(&key) else {
            return error_outcome(
                id,
                Failure::new("EINVAL", "no chunked transfer in progress"),
                control.quiet,
            );
        };

        let total = pending.data.len().checked_add(data.len());
        if !total.is_some_and(|total| total <= limits.max_payload_bytes) {
            self.pending.remove(&key);
            if self.active == Some(key) {
                self.refresh_active();
            }
            return error_outcome(
                id,
                Failure::new("ENOSPC", "payload exceeds maximum payload bytes"),
                control.quiet,
            );
        }
        if pending.data.try_reserve(data.len()).is_err() {
            self.pending.remove(&key);
            if self.active == Some(key) {
                self.refresh_active();
            }
            return error_outcome(id, Failure::new("ENOSPC", "out of memory"), control.quiet);
        }
        pending.data.extend_from_slice(data);

        if control.more == Some(1) {
            return KittyOutcome::default();
        }

        let Some(pending) = self.pending.remove(&key) else {
            return error_outcome(
                id,
                Failure::new("EINVAL", "no chunked transfer in progress"),
                control.quiet,
            );
        };
        if self.active == Some(key) {
            self.refresh_active();
        }
        self.deliver_pending(control, pending, limits, cell_width, cell_height)
    }

    /// Points `active` at the newest remaining pending upload, if any.
    pub(super) fn refresh_active(&mut self) {
        self.active = self.pending.keys().next_back().copied();
    }
}
