// SPDX-License-Identifier: GPL-3.0-or-later

//! Position, stacking, quiet and delete keys for kitty control data.

use super::super::control::Control;
use super::super::replies::Failure;
use super::numbers::{parse_i32, parse_u32};

pub(super) fn parse_position_key(
    control: &mut Control,
    key: u8,
    value: &[u8],
) -> Result<(), Failure> {
    let invalid = Failure::new("EINVAL", "invalid control value");
    match key {
        b'x' => {
            control.x = parse_i32(value).ok_or(invalid)?;
            control.has_x = true;
            control.has_command_key = true;
        }
        b'y' => {
            control.y = parse_i32(value).ok_or(invalid)?;
            control.has_y = true;
            control.has_command_key = true;
        }
        b'X' => {
            control.x_pixel = parse_i32(value).ok_or(invalid)?;
            control.has_command_key = true;
        }
        b'Y' => {
            let signed = parse_i32(value);
            let unsigned = parse_u32(value);
            if signed.is_none() && unsigned.is_none() {
                return Err(invalid);
            }
            if let Some(signed) = signed {
                control.y_pixel = signed;
            }
            if let Some(unsigned) = unsigned {
                control.background = Some(unsigned);
            }
            control.has_command_key = true;
        }
        b'z' => {
            control.z = parse_i32(value).ok_or(invalid)?;
            control.has_command_key = true;
        }
        b'q' => {
            let quiet = parse_u32(value).ok_or(invalid)?;
            if quiet > 2 {
                return Err(invalid);
            }
            control.quiet = quiet as u8;
            control.has_quiet = true;
        }
        b'd' => {
            if value.len() != 1 {
                return Err(invalid);
            }
            control.delete = Some(value[0]);
            control.has_command_key = true;
        }
        _ => {}
    }
    Ok(())
}
