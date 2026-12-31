// SPDX-License-Identifier: GPL-3.0-or-later

//! PNG scanline filter helpers.

pub(super) fn paeth(left: u8, up: u8, upper_left: u8) -> u8 {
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

/// Applies the selected per-row PNG filters to raw scanline bytes.
pub(super) fn filtered_scanlines(rows: &[Vec<u8>], bpp: usize, filters: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    for (y, row) in rows.iter().enumerate() {
        let filter = filters.get(y).copied().unwrap_or(0);
        out.push(filter);
        for (index, &value) in row.iter().enumerate() {
            let left = if index >= bpp { row[index - bpp] } else { 0 };
            let up = if y > 0 { rows[y - 1][index] } else { 0 };
            let upper_left = if y > 0 && index >= bpp {
                rows[y - 1][index - bpp]
            } else {
                0
            };
            let predictor = match filter {
                0 => 0,
                1 => left,
                2 => up,
                3 => ((u16::from(left) + u16::from(up)) / 2) as u8,
                4 => paeth(left, up, upper_left),
                _ => panic!("unsupported test filter {filter}"),
            };
            out.push(value.wrapping_sub(predictor));
        }
    }
    out
}
