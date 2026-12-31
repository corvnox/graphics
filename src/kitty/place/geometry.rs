// SPDX-License-Identifier: GPL-3.0-or-later

//! Kitty placement cell-count derivation.

use super::super::control::Control;
use super::super::types::KittyPlacement;
use crate::types::RgbaImage;

/// Builds a placement from control data, deriving omitted cell counts when the
/// image dimensions and cell dimensions are known.
pub(crate) fn build_placement(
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
