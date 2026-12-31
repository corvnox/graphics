// SPDX-License-Identifier: GPL-3.0-or-later

//! Sixel glyph drawing and pixel writing.

use super::state::Decoder;
use crate::error::GraphicsError;

impl Decoder<'_> {
    /// Advances `count` columns painting one sixel glyph value.
    pub(super) fn draw_run(
        &mut self,
        count: u64,
        bits: u8,
        pixels: Option<&mut [u8]>,
        width: u64,
        height: u64,
    ) -> Result<(), GraphicsError> {
        let x_end = self
            .x
            .checked_add(count)
            .ok_or_else(|| GraphicsError::new("sixel cursor x overflow"))?;
        let band_end = self
            .y
            .checked_add(6)
            .ok_or_else(|| GraphicsError::new("sixel cursor y overflow"))?;
        if x_end > self.max_dimension || band_end > self.max_dimension {
            return Err(GraphicsError::new("sixel image exceeds maximum dimension"));
        }

        self.drawn_width = self.drawn_width.max(x_end);
        self.drawn_height = self.drawn_height.max(band_end);

        if let Some(buffer) = pixels {
            let column_start = self.x.min(width);
            let column_end = x_end.min(width);
            let columns = column_end.saturating_sub(column_start);
            let row_limit = band_end.min(height);

            let mut visible_rows = 0u64;
            let mut scan_bits = bits;
            while scan_bits != 0 {
                let bit = u64::from(scan_bits.trailing_zeros());
                scan_bits &= scan_bits - 1;
                if self.y + bit < row_limit {
                    visible_rows += 1;
                }
            }

            let cost = columns.saturating_mul(visible_rows);
            if cost > 0 {
                if let Some(budget) = self.work_budget.as_mut() {
                    if *budget < cost {
                        return Err(GraphicsError::new("sixel drawing exceeds work budget"));
                    }
                    *budget -= cost;
                }

                let color = self.registers[self.current];
                let color_pixel = [color.r, color.g, color.b, 255];
                let mut remaining = bits;
                while remaining != 0 {
                    let bit = u64::from(remaining.trailing_zeros());
                    remaining &= remaining - 1;
                    let row = self.y + bit;
                    if row < row_limit && column_start < column_end {
                        let row_start = usize::try_from(row * width)
                            .ok()
                            .and_then(|offset| offset.checked_mul(4))
                            .ok_or_else(|| GraphicsError::new("sixel pixel offset overflow"))?;
                        for column in column_start..column_end {
                            let column = usize::try_from(column)
                                .map_err(|_| GraphicsError::new("sixel pixel offset overflow"))?;
                            let offset = row_start + column * 4;
                            if let Some(target) = buffer.get_mut(offset..offset + 4) {
                                target.copy_from_slice(&color_pixel);
                            }
                        }
                    }
                }
            }
        }

        self.x = x_end;
        Ok(())
    }
}
