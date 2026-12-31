// SPDX-License-Identifier: GPL-3.0-or-later

//! Placement insertion, relative placement validation and cascade removal.

mod add;
mod cascade;
mod failure;
mod relative;

pub(super) use failure::PlacementFailure;
