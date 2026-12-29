// SPDX-License-Identifier: GPL-3.0-or-later

//! Numeric value parsing and per-key kitty control-data handling.

use super::control::Control;
use super::replies::Failure;

/// Parses a decimal `u32` with no sign or whitespace.
fn parse_u32(bytes: &[u8]) -> Option<u32> {
    if bytes.is_empty() {
        return None;
    }
    let mut value = 0u32;
    for &byte in bytes {
        if !byte.is_ascii_digit() {
            return None;
        }
        value = value.checked_mul(10)?.checked_add(u32::from(byte - b'0'))?;
    }
    Some(value)
}

/// Parses a decimal `i32` with an optional leading `-`.
fn parse_i32(bytes: &[u8]) -> Option<i32> {
    let (negative, digits) = if let Some(rest) = bytes.strip_prefix(b"-") {
        (true, rest)
    } else {
        (false, bytes)
    };
    if digits.is_empty() {
        return None;
    }
    let mut magnitude = 0i64;
    for &byte in digits {
        if !byte.is_ascii_digit() {
            return None;
        }
        magnitude = magnitude
            .checked_mul(10)?
            .checked_add(i64::from(byte - b'0'))?;
        if magnitude > 2_147_483_648 {
            return None;
        }
    }
    if negative {
        Some((-magnitude) as i32)
    } else if magnitude > 2_147_483_647 {
        None
    } else {
        Some(magnitude as i32)
    }
}

/// Parses and stores one control-data key/value pair.
pub(super) fn parse_control_entry(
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
        // Feature-query key and unsupported keys are safely ignored.
        _ => {}
    }
    Ok(())
}
