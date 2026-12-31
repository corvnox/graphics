// SPDX-License-Identifier: GPL-3.0-or-later

//! Kitty decoder state, constructors and payload entry point.

use alloc::collections::BTreeMap;

use super::super::control::{parse_control, split_payload};
use super::super::replies::error_outcome;
use super::super::types::KittyOutcome;
use super::pending::Pending;
use crate::types::Limits;

/// Stateful decoder for kitty graphics commands.
///
/// The decoder keeps only bounded, in-progress chunk accumulations, keyed by
/// image id (`0` for commands without an id). Chunk data is accumulated as
/// base64 text and bounded by [`Limits::max_payload_bytes`]; the number of
/// simultaneous partial uploads is bounded by [`Limits::max_images`].
#[derive(Debug, Default)]
pub struct KittyDecoder {
    pub(super) pending: BTreeMap<u32, Pending>,
    pub(super) active: Option<u32>,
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
}
