// SPDX-License-Identifier: GPL-3.0-or-later

//! Query action (`a=q`) validation and acknowledgement.

use super::control::Control;
use super::replies::{CommandResult, Failure};
use super::transmit::{check_medium, decode_kitty_image};
use super::types::KittyAction;
use crate::types::Limits;

/// Processes `a=q`.
pub(super) fn query(control: &Control, data: &[u8], limits: &Limits) -> CommandResult {
    if let Err(failure) = check_medium(control) {
        return CommandResult::error(control.image_id.unwrap_or(0), failure);
    }
    if !data.is_empty() && decode_kitty_image(control, data, limits).is_err() {
        return CommandResult::error(
            control.image_id.unwrap_or(0),
            Failure::new("EINVAL", "invalid query image data"),
        );
    }
    let id = control.image_id;
    CommandResult {
        action: Some(KittyAction::Query { id }),
        reply: Some(Ok(id.unwrap_or(0))),
        changed: false,
    }
}
