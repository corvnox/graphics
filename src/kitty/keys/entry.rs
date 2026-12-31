// SPDX-License-Identifier: GPL-3.0-or-later

//! Control-data key dispatch.

use super::super::control::Control;
use super::super::replies::Failure;
use super::command::parse_command_key;
use super::placement::parse_placement_key;
use super::position::parse_position_key;

/// Parses and stores one control-data key/value pair.
pub(crate) fn parse_control_entry(
    control: &mut Control,
    key: u8,
    value: &[u8],
) -> Result<(), Failure> {
    match key {
        b'a' | b't' | b'f' | b'o' | b'i' | b'p' | b'm' | b's' | b'v' | b'c' | b'r' => {
            parse_command_key(control, key, value)
        }
        b'x' | b'y' | b'X' | b'Y' | b'z' | b'q' | b'd' => parse_position_key(control, key, value),
        b'U' | b'C' | b'P' | b'Q' | b'H' | b'V' | b'w' | b'h' | b'N' => {
            parse_placement_key(control, key, value)
        }
        // Feature-query key and unsupported keys are safely ignored.
        _ => Ok(()),
    }
}
