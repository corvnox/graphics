// SPDX-License-Identifier: GPL-3.0-or-later

//! Numeric value parsing and per-key kitty control-data handling.

mod command;
mod entry;
mod numbers;
mod placement;
mod position;

pub(super) use entry::parse_control_entry;
