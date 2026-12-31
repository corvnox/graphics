// SPDX-License-Identifier: GPL-3.0-or-later

//! Kitty placement option extraction and validation.

use super::super::control::Control;
use super::super::replies::Failure;
use super::super::types::KittyPlacementOptions;

/// Builds the optional placement metadata carried alongside a placement action.
pub(crate) fn placement_options(control: &Control) -> KittyPlacementOptions {
    KittyPlacementOptions {
        unicode_placeholder: control.unicode_placeholder,
        no_cursor_move: control.cursor_policy == Some(1),
        parent_image: control.parent_image,
        parent_placement: control.parent_placement,
        h_offset: control.h_offset,
        v_offset: control.v_offset,
        source_width: control.source_width,
        source_height: control.source_height,
        transient: control.transient,
    }
}

/// Rejects combinations that the protocol defines as invalid.
pub(crate) fn validate_placement_options(control: &Control) -> Result<(), Failure> {
    if control
        .background
        .is_some_and(|color| color > i32::MAX as u32)
    {
        return Err(Failure::new("EINVAL", "invalid placement Y offset"));
    }
    let relative = control.parent_image.is_some() || control.parent_placement.is_some();
    if control.unicode_placeholder && relative {
        return Err(Failure::new(
            "EINVAL",
            "virtual placement cannot be relative",
        ));
    }
    Ok(())
}
