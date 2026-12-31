// SPDX-License-Identifier: GPL-3.0-or-later

//! Kitty `a=p` placement command action.

use super::super::control::Control;
use super::super::replies::{CommandResult, Failure};
use super::super::types::KittyAction;
use super::geometry::build_placement;
use super::options::validate_placement_options;

/// Processes `a=p`.
pub(crate) fn place(control: &Control) -> CommandResult {
    let Some(image_id) = control.image_id else {
        return CommandResult::error(
            control.placement_id.unwrap_or(0),
            Failure::new("ENOENT", "image not found"),
        );
    };
    if let Err(failure) = validate_placement_options(control) {
        return CommandResult::error(image_id, failure);
    }
    CommandResult {
        action: Some(KittyAction::Place {
            image_id,
            placement: build_placement(control, None, 0, 0),
        }),
        reply: Some(Ok(image_id)),
        changed: true,
    }
}
