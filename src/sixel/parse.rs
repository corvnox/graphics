// SPDX-License-Identifier: GPL-3.0-or-later

//! Sixel payload parsing loop.

use super::constants::{SIXEL_MAX, SIXEL_MIN};
use super::numbers::read_required;
use super::state::Decoder;
use crate::error::GraphicsError;

impl Decoder<'_> {
    /// Parses the entire payload, optionally painting into `pixels`.
    ///
    /// When `pixels` is `None`, only syntax, numeric ranges and dimension
    /// limits are validated and the final extent is accumulated. When it is
    /// `Some`, the final canvas dimensions are `width` by `height` and drawing
    /// is clipped to them.
    pub(super) fn run(
        &mut self,
        mut pixels: Option<&mut [u8]>,
        width: u64,
        height: u64,
    ) -> Result<(), GraphicsError> {
        let mut pos = 0usize;

        while pos < self.bytes.len() {
            let byte = self.bytes[pos];
            match byte {
                b'#' => {
                    pos += 1;
                    self.parse_color(&mut pos)?;
                }
                b'"' => {
                    pos += 1;
                    self.parse_raster(&mut pos)?;
                }
                b'!' => {
                    pos += 1;
                    let count = read_required(self.bytes, &mut pos, "sixel repeat count missing")?;
                    let count = u64::from(count.max(1));
                    let target = *self
                        .bytes
                        .get(pos)
                        .ok_or_else(|| GraphicsError::new("sixel repeat target missing"))?;
                    if !(SIXEL_MIN..=SIXEL_MAX).contains(&target) {
                        return Err(GraphicsError::new(
                            "sixel repeat target is not a sixel character",
                        ));
                    }
                    pos += 1;
                    self.draw_run(
                        count,
                        target - SIXEL_MIN,
                        pixels.as_deref_mut(),
                        width,
                        height,
                    )?;
                }
                b'$' => {
                    pos += 1;
                    self.x = 0;
                }
                b'-' => {
                    pos += 1;
                    self.x = 0;
                    self.y = self
                        .y
                        .checked_add(6)
                        .ok_or_else(|| GraphicsError::new("sixel cursor overflow"))?;
                }
                SIXEL_MIN..=SIXEL_MAX => {
                    pos += 1;
                    self.draw_run(1, byte - SIXEL_MIN, pixels.as_deref_mut(), width, height)?;
                }
                _ => return Err(GraphicsError::new("invalid byte in sixel payload")),
            }
        }

        Ok(())
    }
}
