// SPDX-License-Identifier: GPL-3.0-or-later

//! Command and size keys for kitty control data.

use super::super::control::Control;
use super::super::replies::Failure;
use super::numbers::parse_u32;

pub(super) fn parse_command_key(
    control: &mut Control,
    key: u8,
    value: &[u8],
) -> Result<(), Failure> {
    let invalid = Failure::new("EINVAL", "invalid control value");
    match key {
        b'a' => {
            if value.len() != 1 {
                return Err(invalid);
            }
            control.action = Some(value[0]);
            control.has_command_key = true;
        }
        b't' => {
            if value.len() != 1 {
                return Err(invalid);
            }
            control.medium = Some(value[0]);
            control.has_command_key = true;
        }
        b'f' => {
            control.format = Some(parse_u32(value).ok_or(invalid)?);
            control.has_command_key = true;
        }
        b'o' => {
            if value.len() != 1 {
                return Err(invalid);
            }
            control.compression = Some(value[0]);
            control.has_command_key = true;
        }
        b'i' => {
            let id = parse_u32(value).ok_or(invalid)?;
            control.has_id = true;
            control.image_id = (id != 0).then_some(id);
        }
        b'p' => {
            let id = parse_u32(value).ok_or(invalid)?;
            control.placement_id = (id != 0).then_some(id);
            control.has_command_key = true;
        }
        b'm' => {
            let more = parse_u32(value).ok_or(invalid)?;
            if more > 1 {
                return Err(invalid);
            }
            control.more = Some(more as u8);
            control.saw_more = true;
        }
        b's' => {
            control.width = parse_u32(value).ok_or(invalid)?;
            control.has_command_key = true;
        }
        b'v' => {
            control.height = parse_u32(value).ok_or(invalid)?;
            control.has_command_key = true;
        }
        b'c' => {
            let cols = parse_u32(value).ok_or(invalid)?;
            control.cols = (cols != 0).then_some(cols);
            control.has_command_key = true;
        }
        b'r' => {
            let rows = parse_u32(value).ok_or(invalid)?;
            control.rows = (rows != 0).then_some(rows);
            control.has_command_key = true;
        }
        _ => {}
    }
    Ok(())
}
