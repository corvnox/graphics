// SPDX-License-Identifier: GPL-3.0-or-later

//! Compose rectangle coordinate conversion and bounds validation.

use super::super::animation::AnimationFailure;
use super::super::frames::{Rect, rect_in_bounds};
use crate::kitty::KittyCompose;

pub(super) fn resolve_rects(
    image_width: u32,
    image_height: u32,
    compose: KittyCompose,
) -> Result<(Rect, Rect), AnimationFailure> {
    let x = u32::try_from(compose.x)
        .map_err(|_| AnimationFailure::new("EINVAL", "negative compose offset"))?;
    let y = u32::try_from(compose.y)
        .map_err(|_| AnimationFailure::new("EINVAL", "negative compose offset"))?;
    let source_x = u32::try_from(compose.source_x)
        .map_err(|_| AnimationFailure::new("EINVAL", "negative compose offset"))?;
    let source_y = u32::try_from(compose.source_y)
        .map_err(|_| AnimationFailure::new("EINVAL", "negative compose offset"))?;
    let width = compose.width.unwrap_or(image_width);
    let height = compose.height.unwrap_or(image_height);
    let dest_rect = Rect {
        x,
        y,
        width,
        height,
    };
    let source_rect = Rect {
        x: source_x,
        y: source_y,
        width,
        height,
    };
    if !rect_in_bounds(image_width, image_height, dest_rect)
        || !rect_in_bounds(image_width, image_height, source_rect)
    {
        return Err(AnimationFailure::new(
            "EINVAL",
            "compose rectangle out of bounds",
        ));
    }
    Ok((dest_rect, source_rect))
}
