// SPDX-License-Identifier: GPL-3.0-or-later

//! Placement geometry derivation and the `a=p` action.

use super::control::Control;
use super::replies::{CommandResult, Failure};
use super::types::{KittyAction, KittyPlacement, KittyPlacementOptions};
use crate::types::RgbaImage;

/// Builds the optional placement metadata carried alongside a placement action.
pub(super) fn placement_options(control: &Control) -> KittyPlacementOptions {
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
pub(super) fn validate_placement_options(control: &Control) -> Result<(), Failure> {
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

/// Builds a placement from control data, deriving omitted cell counts when the
/// image dimensions and cell dimensions are known.
pub(super) fn build_placement(
    control: &Control,
    image: Option<&RgbaImage>,
    cell_width: u32,
    cell_height: u32,
) -> KittyPlacement {
    let mut cols = control.cols;
    let mut rows = control.rows;

    if let Some(image) = image {
        let width = u64::from(image.width);
        let height = u64::from(image.height);
        let cell_w = u64::from(cell_width);
        let cell_h = u64::from(cell_height);
        match (cols, rows) {
            (None, None) => {
                if cell_w > 0 {
                    cols = Some(clamp_u32(width.div_ceil(cell_w).max(1)));
                }
                if cell_h > 0 {
                    rows = Some(clamp_u32(height.div_ceil(cell_h).max(1)));
                }
            }
            (Some(c), None) => {
                if cell_w > 0 && cell_h > 0 {
                    let display_width = u64::from(c).saturating_mul(cell_w);
                    let display_height = display_width.saturating_mul(height).div_ceil(width);
                    rows = Some(clamp_u32(display_height.div_ceil(cell_h).max(1)));
                }
            }
            (None, Some(r)) => {
                if cell_w > 0 && cell_h > 0 {
                    let display_height = u64::from(r).saturating_mul(cell_h);
                    let display_width = display_height.saturating_mul(width).div_ceil(height);
                    cols = Some(clamp_u32(display_width.div_ceil(cell_w).max(1)));
                }
            }
            (Some(_), Some(_)) => {}
        }
    }

    KittyPlacement {
        id: control.placement_id,
        cols,
        rows,
        x: control.x,
        y: control.y,
        x_pixel: control.x_pixel,
        y_pixel: control.y_pixel,
        z: control.z,
    }
}

/// Clamps a derived cell count to the `u32` range.
fn clamp_u32(value: u64) -> u32 {
    u32::try_from(value).unwrap_or(u32::MAX)
}

/// Processes `a=p`.
pub(super) fn place(control: &Control) -> CommandResult {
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
