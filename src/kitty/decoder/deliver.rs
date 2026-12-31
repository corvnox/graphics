// SPDX-License-Identifier: GPL-3.0-or-later

//! Completed chunked kitty transmission delivery.

use super::super::control::Control;
use super::super::replies::process_command;
use super::super::types::KittyOutcome;
use super::pending::Pending;
use super::state::KittyDecoder;
use crate::types::Limits;

impl KittyDecoder {
    pub(super) fn deliver_pending(
        &mut self,
        control: Control,
        pending: Pending,
        limits: &Limits,
        cell_width: u32,
        cell_height: u32,
    ) -> KittyOutcome {
        let mut header = pending.control;
        if header.image_id.is_none() && control.has_id && control.image_id.is_some() {
            header.image_id = control.image_id;
        }
        let quiet = if control.has_quiet {
            control.quiet
        } else {
            header.quiet
        };
        let action = header.action.unwrap_or(b't');
        if action == b'd' {
            self.reset();
        }
        process_command(
            &header,
            &pending.data,
            limits,
            cell_width,
            cell_height,
            action,
            quiet,
        )
    }
}
