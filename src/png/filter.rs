// SPDX-License-Identifier: GPL-3.0-or-later

//! PNG scanline filter predictors and per-row reconstruction.

use super::bytes::error;
use crate::error::GraphicsError;

/// Paeth filter predictor from the PNG specification.
fn paeth(left: u8, up: u8, upper_left: u8) -> u8 {
    let prediction = i32::from(left) + i32::from(up) - i32::from(upper_left);
    let left_distance = (prediction - i32::from(left)).abs();
    let up_distance = (prediction - i32::from(up)).abs();
    let diagonal_distance = (prediction - i32::from(upper_left)).abs();
    if left_distance <= up_distance && left_distance <= diagonal_distance {
        left
    } else if up_distance <= diagonal_distance {
        up
    } else {
        upper_left
    }
}

/// Reverses one scanline's PNG filter in place.
pub(super) fn unfilter_row(
    raw: &mut [u8],
    data_start: usize,
    row_bytes: usize,
    bpp: usize,
    previous: Option<usize>,
    filter: u8,
) -> Result<(), GraphicsError> {
    match filter {
        0 => {}
        1 => {
            for index in bpp..row_bytes {
                let left = raw[data_start + index - bpp];
                let current = raw[data_start + index];
                raw[data_start + index] = current.wrapping_add(left);
            }
        }
        2 => {
            if let Some(previous) = previous {
                for index in 0..row_bytes {
                    let up = raw[previous + index];
                    let current = raw[data_start + index];
                    raw[data_start + index] = current.wrapping_add(up);
                }
            }
        }
        3 => {
            for index in 0..row_bytes {
                let left = if index >= bpp {
                    raw[data_start + index - bpp]
                } else {
                    0
                };
                let up = previous.map_or(0, |start| raw[start + index]);
                let average = ((u16::from(left) + u16::from(up)) / 2) as u8;
                let current = raw[data_start + index];
                raw[data_start + index] = current.wrapping_add(average);
            }
        }
        4 => {
            for index in 0..row_bytes {
                let left = if index >= bpp {
                    raw[data_start + index - bpp]
                } else {
                    0
                };
                let up = previous.map_or(0, |start| raw[start + index]);
                let upper_left = if index >= bpp {
                    previous.map_or(0, |start| raw[start + index - bpp])
                } else {
                    0
                };
                let predictor = paeth(left, up, upper_left);
                let current = raw[data_start + index];
                raw[data_start + index] = current.wrapping_add(predictor);
            }
        }
        _ => return Err(error("PNG scanline filter type is invalid")),
    }
    Ok(())
}
