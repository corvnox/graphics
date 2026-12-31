// SPDX-License-Identifier: GPL-3.0-or-later

//! Placement metadata keys for kitty control data.

use super::super::control::Control;
use super::super::replies::Failure;
use super::numbers::{parse_i32, parse_u32};

pub(super) fn parse_placement_key(
    control: &mut Control,
    key: u8,
    value: &[u8],
) -> Result<(), Failure> {
    let invalid = Failure::new("EINVAL", "invalid control value");
    match key {
        b'U' => {
            let flag = parse_u32(value).ok_or(invalid)?;
            if flag > 1 {
                return Err(invalid);
            }
            control.unicode_placeholder = flag == 1;
            control.has_command_key = true;
        }
        b'C' => {
            let policy = parse_u32(value).ok_or(invalid)?;
            if policy > 1 {
                return Err(invalid);
            }
            control.cursor_policy = Some(policy);
            control.has_command_key = true;
        }
        b'P' => {
            let id = parse_u32(value).ok_or(invalid)?;
            control.parent_image = (id != 0).then_some(id);
            control.has_command_key = true;
        }
        b'Q' => {
            let id = parse_u32(value).ok_or(invalid)?;
            control.parent_placement = (id != 0).then_some(id);
            control.has_command_key = true;
        }
        b'H' => {
            control.h_offset = parse_i32(value).ok_or(invalid)?;
            control.has_command_key = true;
        }
        b'V' => {
            control.v_offset = parse_i32(value).ok_or(invalid)?;
            control.has_command_key = true;
        }
        b'w' => {
            control.source_width = parse_u32(value).ok_or(invalid)?;
            control.has_command_key = true;
        }
        b'h' => {
            control.source_height = parse_u32(value).ok_or(invalid)?;
            control.has_command_key = true;
        }
        b'N' => {
            let hints = parse_u32(value).ok_or(invalid)?;
            control.transient = hints & 1 != 0;
            control.has_command_key = true;
        }
        _ => {}
    }
    Ok(())
}
