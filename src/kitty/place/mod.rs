// SPDX-License-Identifier: GPL-3.0-or-later

//! Placement geometry derivation and the `a=p` action.

mod action;
mod geometry;
mod options;

pub(super) use action::place;
pub(super) use geometry::build_placement;
pub(super) use options::{placement_options, validate_placement_options};
