// SPDX-License-Identifier: GPL-3.0-or-later

//! Pixel rectangle geometry helpers.

/// A pixel rectangle inside an image or frame.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Rect {
    pub(crate) x: u32,
    pub(crate) y: u32,
    pub(crate) width: u32,
    pub(crate) height: u32,
}

/// Returns true when the rectangle fits inside `image_width x image_height`.
pub(crate) fn rect_in_bounds(image_width: u32, image_height: u32, rect: Rect) -> bool {
    rect.width != 0
        && rect.height != 0
        && rect
            .x
            .checked_add(rect.width)
            .is_some_and(|right| right <= image_width)
        && rect
            .y
            .checked_add(rect.height)
            .is_some_and(|bottom| bottom <= image_height)
}

/// Returns true when two axis-aligned rectangles overlap.
pub(crate) fn rects_overlap(a: Rect, b: Rect) -> bool {
    let a_right = a.x.saturating_add(a.width);
    let a_bottom = a.y.saturating_add(a.height);
    let b_right = b.x.saturating_add(b.width);
    let b_bottom = b.y.saturating_add(b.height);
    a.x < b_right && b.x < a_right && a.y < b_bottom && b.y < a_bottom
}
