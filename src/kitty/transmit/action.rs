// SPDX-License-Identifier: GPL-3.0-or-later

//! Kitty `a=t` and `a=T` transmit actions.

use super::super::control::Control;
use super::super::place::{build_placement, validate_placement_options};
use super::super::replies::CommandResult;
use super::super::types::KittyAction;
use super::decode::decode_kitty_image;
use crate::types::Limits;

/// Processes `a=t` or `a=T`.
pub(crate) fn transmit(
    control: &Control,
    data: &[u8],
    limits: &Limits,
    cell_width: u32,
    cell_height: u32,
    display: bool,
) -> CommandResult {
    let id = control.image_id;
    let image = match decode_kitty_image(control, data, limits) {
        Ok(image) => image,
        Err(failure) => return CommandResult::error(id.unwrap_or(0), failure),
    };
    if display && let Err(failure) = validate_placement_options(control) {
        return CommandResult::error(id.unwrap_or(0), failure);
    }
    let placement = if display {
        Some(build_placement(
            control,
            Some(&image),
            cell_width,
            cell_height,
        ))
    } else {
        None
    };
    CommandResult {
        action: Some(KittyAction::Transmit {
            id,
            image,
            placement,
        }),
        reply: id.map(Ok),
        changed: true,
    }
}
