// SPDX-License-Identifier: GPL-3.0-or-later

//! Frame rectangle pixel composition and stateless time-based frame selection.

mod canvas;
mod rect;
mod select;
mod write;

pub(super) use canvas::{background_canvas, clone_image, extract_rect};
pub(super) use rect::{Rect, rect_in_bounds, rects_overlap};
pub(super) use write::write_rect;
