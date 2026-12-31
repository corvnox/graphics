// SPDX-License-Identifier: GPL-3.0-or-later

//! New kitty command and chunked-transfer start handling.

use alloc::vec::Vec;

use super::super::control::Control;
use super::super::replies::{Failure, error_outcome, process_command};
use super::super::types::KittyOutcome;
use super::pending::Pending;
use super::state::KittyDecoder;
use crate::types::Limits;

impl KittyDecoder {
    /// Handles a payload that starts a new command or a chunked transfer.
    pub(super) fn handle_new_command(
        &mut self,
        control: Control,
        data: &[u8],
        limits: &Limits,
        cell_width: u32,
        cell_height: u32,
    ) -> KittyOutcome {
        let quiet = control.quiet;
        let id = control.image_id.unwrap_or(0);

        if control.saw_more && control.more == Some(1) {
            let key = id;
            let exists = self.pending.contains_key(&key);
            if !exists && self.pending.len() >= limits.max_images {
                return error_outcome(
                    id,
                    Failure::new("ENOSPC", "too many pending transmissions"),
                    quiet,
                );
            }
            if data.len() > limits.max_payload_bytes {
                self.pending.remove(&key);
                if self.active == Some(key) {
                    self.refresh_active();
                }
                return error_outcome(
                    id,
                    Failure::new("ENOSPC", "payload exceeds maximum payload bytes"),
                    quiet,
                );
            }
            let mut buffer = Vec::new();
            if buffer.try_reserve_exact(data.len()).is_err() {
                return error_outcome(id, Failure::new("ENOSPC", "out of memory"), quiet);
            }
            buffer.extend_from_slice(data);
            self.pending.insert(
                key,
                Pending {
                    control,
                    data: buffer,
                },
            );
            self.active = Some(key);
            return KittyOutcome::default();
        }

        let action = control.action.unwrap_or(b't');
        if action == b'd' {
            self.reset();
        }
        process_command(
            &control,
            data,
            limits,
            cell_width,
            cell_height,
            action,
            quiet,
        )
    }
}
