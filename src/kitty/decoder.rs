// SPDX-License-Identifier: GPL-3.0-or-later

//! Stateful kitty graphics decoder with bounded chunk accumulation.

use alloc::collections::BTreeMap;
use alloc::vec::Vec;

use super::control::{Control, parse_control, split_payload};
use super::replies::{Failure, error_outcome, process_command};
use super::types::KittyOutcome;
use crate::types::Limits;

/// A partially received chunked transmission.
#[derive(Debug)]
struct Pending {
    control: Control,
    data: Vec<u8>,
}

/// Stateful decoder for kitty graphics commands.
///
/// The decoder keeps only bounded, in-progress chunk accumulations, keyed by
/// image id (`0` for commands without an id). Chunk data is accumulated as
/// base64 text and bounded by [`Limits::max_payload_bytes`]; the number of
/// simultaneous partial uploads is bounded by [`Limits::max_images`].
#[derive(Debug, Default)]
pub struct KittyDecoder {
    pending: BTreeMap<u32, Pending>,
    active: Option<u32>,
}

impl KittyDecoder {
    /// Creates an empty decoder with no pending chunked transmissions.
    pub const fn new() -> Self {
        Self {
            pending: BTreeMap::new(),
            active: None,
        }
    }

    /// Discards all pending chunked transmissions and active transfer state.
    pub fn reset(&mut self) {
        self.pending.clear();
        self.active = None;
    }

    /// Parses and dispatches one kitty graphics payload.
    ///
    /// The payload is the control-data and base64-image portion of an APC
    /// sequence, with an optional leading `G` byte accepted and stripped.
    /// `cell_width` and `cell_height` are used to resolve omitted placement
    /// column/row counts for transmitted images when they are non-zero.
    ///
    /// Unsupported control keys are ignored. Unsupported actions, media,
    /// formats, malformed control data, invalid image data and limit
    /// violations produce at most one bounded error reply and no actions.
    /// Quiet mode (`q=1`) suppresses `OK` replies; `q=2` suppresses all
    /// replies. A delete command aborts any partially received transmission.
    pub fn handle(
        &mut self,
        payload: &[u8],
        limits: &Limits,
        cell_width: u32,
        cell_height: u32,
    ) -> KittyOutcome {
        let payload = payload.strip_prefix(b"G").unwrap_or(payload);
        let (control_bytes, data) = split_payload(payload);

        let control = match parse_control(control_bytes) {
            Ok(control) => control,
            Err((failure, id, quiet)) => {
                return error_outcome(id.unwrap_or(0), failure, quiet);
            }
        };

        let continuation = control.saw_more
            && (!control.has_command_key
                || (control.action == Some(b'f')
                    && control
                        .image_id
                        .is_none_or(|id| self.pending.contains_key(&id))));
        if continuation {
            return self.handle_continuation(control, data, limits, cell_width, cell_height);
        }

        self.handle_new_command(control, data, limits, cell_width, cell_height)
    }

    /// Handles a payload that starts a new command or a chunked transfer.
    fn handle_new_command(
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

    /// Handles a continuation chunk (`m` present, no command keys).
    fn handle_continuation(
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

    /// Points `active` at the newest remaining pending upload, if any.
    fn refresh_active(&mut self) {
        self.active = self.pending.keys().next_back().copied();
    }
}
